use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

static SETTINGS_TMP_SEQ: AtomicU64 = AtomicU64::new(0);
// Serializes settings writes so set_app_settings and persist_settings
// (update checker) cannot interleave autostart + file + cache updates.
static SETTINGS_WRITE_LOCK: Mutex<()> = Mutex::new(());

use serde::{Deserialize, Serialize};

use crate::paths;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppSettings {
    pub start_on_login: bool,
    pub start_hidden: bool,
    pub close_to_tray: bool,
    pub per_app_tray_icons: bool,
    pub scale: f64,
    pub theme_mode: String,
    pub background_animation: String,
    pub update_checks: bool,
    pub dismissed_update_version: String,
    pub notes_seen_version: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            start_on_login: false,
            start_hidden: false,
            close_to_tray: false,
            per_app_tray_icons: false,
            scale: 1.0,
            theme_mode: "system-full".to_string(),
            background_animation: "static".to_string(),
            update_checks: true,
            dismissed_update_version: String::new(),
            notes_seen_version: String::new(),
        }
    }
}

fn sanitize(settings: &mut AppSettings) {
    settings.scale = settings.scale.clamp(0.8, 1.5);
    if !matches!(
        settings.theme_mode.as_str(),
        "system-full"
            | "system-accent"
            | "light"
            | "dark"
            | "sudo-systems-dark"
            | "sudo-systems-light"
    ) {
        settings.theme_mode = "system-full".to_string();
    }
    if !matches!(
        settings.background_animation.as_str(),
        "animated" | "static" | "off"
    ) {
        settings.background_animation = "static".to_string();
    }
}

fn settings_path() -> Result<PathBuf, String> {
    Ok(paths::config_dir()?.join("settings.json"))
}

static SETTINGS_CACHE: OnceLock<Mutex<Option<AppSettings>>> = OnceLock::new();

pub fn load_settings() -> AppSettings {
    let cache = SETTINGS_CACHE.get_or_init(|| Mutex::new(None));
    if let Some(hit) = cache.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        return hit.clone();
    }
    let loaded = settings_path()
        .map(|p| load_settings_from(&p))
        .unwrap_or_default();
    *cache.lock().unwrap_or_else(|e| e.into_inner()) = Some(loaded.clone());
    loaded
}

pub fn load_settings_from(path: &Path) -> AppSettings {
    let mut settings = std::fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();
    sanitize(&mut settings);
    settings
}

pub fn save_settings_to(path: &Path, settings: &AppSettings) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    // Atomic replace: tray sync reads this file from background threads and
    // must never observe a half-written one. Unique temp name so concurrent
    // saves cannot truncate each other's temp file before the rename.
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = path.with_file_name(format!(
        "{}.tmp.{}.{}.{}",
        path.file_stem().and_then(|s| s.to_str()).unwrap_or("settings"),
        std::process::id(),
        nanos,
        SETTINGS_TMP_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    if let Err(err) = std::fs::write(&tmp, json) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err.to_string());
    }
    if let Err(err) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err.to_string());
    }
    Ok(())
}

pub fn render_autostart_entry(exec: &str) -> String {
    let escaped = crate::launcher::escape_desktop_exec_arg(exec);
    format!(
        "[Desktop Entry]\nType=Application\nName=Sandbox-It\nExec={escaped}\nComment=Sandbox-It\nX-GNOME-Autostart-enabled=true\nHidden=false\n"
    )
}

#[cfg(target_os = "linux")]
pub fn apply_autostart(enabled: bool) -> Result<(), String> {
    let file = dirs::config_dir()
        .ok_or_else(|| "Could not determine config directory".to_string())?
        .join("autostart")
        .join("sandbox-it.desktop");
    if enabled {
        // AppImage runs from a transient mount; APPIMAGE points at the real file.
        let exec = std::env::var_os("APPIMAGE")
            .map(PathBuf::from)
            .or_else(|| std::env::current_exe().ok())
            .ok_or_else(|| "Could not determine the executable path".to_string())?;
        std::fs::create_dir_all(file.parent().unwrap()).map_err(|e| e.to_string())?;
        std::fs::write(&file, render_autostart_entry(&exec.to_string_lossy()))
            .map_err(|e| e.to_string())
    } else {
        match std::fs::remove_file(&file) {
            Ok(_) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn render_launch_agent_plist(exe: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>com.sandbox-it.app</string>
  <key>ProgramArguments</key>
  <array>
    <string>{}</string>
  </array>
  <key>RunAtLoad</key>
  <true/>
</dict>
</plist>
"#,
        xml_escape(exe)
    )
}

#[cfg(target_os = "macos")]
pub fn apply_autostart(enabled: bool) -> Result<(), String> {
    let file = dirs::home_dir()
        .ok_or_else(|| "Could not determine home directory".to_string())?
        .join("Library")
        .join("LaunchAgents")
        .join("com.sandbox-it.app.plist");
    if enabled {
        let exe = std::env::current_exe()
            .map_err(|_| "Could not determine the executable path".to_string())?;
        std::fs::create_dir_all(file.parent().unwrap()).map_err(|e| e.to_string())?;
        // shortcut: takes effect at next login; upgrade to `launchctl bootstrap` for immediate effect
        std::fs::write(&file, render_launch_agent_plist(&exe.to_string_lossy()))
            .map_err(|e| e.to_string())
    } else {
        if file.exists() {
            let uid = unsafe { libc::getuid() };
            let _ = std::process::Command::new("launchctl")
                .args(["bootout", &format!("gui/{uid}")])
                .arg(&file)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
        }
        match std::fs::remove_file(&file) {
            Ok(_) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn apply_autostart(_enabled: bool) -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn get_app_settings() -> AppSettings {
    load_settings()
}

fn sanitize_and_save(settings: &mut AppSettings, path: &Path) -> Result<(), String> {
    sanitize(settings);
    save_settings_to(path, settings)
}

fn refresh_cache(settings: AppSettings) {
    let cache = SETTINGS_CACHE.get_or_init(|| Mutex::new(None));
    *cache.lock().unwrap_or_else(|e| e.into_inner()) = Some(settings);
}

/// Sanitize + persist + refresh the cache, for non-command callers (updates).
pub fn persist_settings(settings: &AppSettings) -> Result<(), String> {
    let _guard = SETTINGS_WRITE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let path = settings_path()?;
    let mut owned = settings.clone();
    sanitize_and_save(&mut owned, &path)?;
    refresh_cache(owned);
    Ok(())
}

#[tauri::command]
pub fn set_app_settings(app: tauri::AppHandle, mut settings: AppSettings) -> Result<(), String> {
    let _guard = SETTINGS_WRITE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // Side effect first; if persisting fails, revert it so stored settings stay truthful.
    let path = settings_path()?;
    let prev = load_settings();
    let autostart_changed = settings.start_on_login != prev.start_on_login;
    if autostart_changed {
        apply_autostart(settings.start_on_login)?;
    }
    match sanitize_and_save(&mut settings, &path) {
        Ok(()) => {
            refresh_cache(settings.clone());
            // Tray-affecting settings (per-app icons, theme, update checks)
            // trigger a tray sync; others don't. Tray sync can shell out for
            // icon resolution, and sync commands run on the main thread, so
            // hand it to a background thread.
            if settings.per_app_tray_icons != prev.per_app_tray_icons
                || settings.theme_mode != prev.theme_mode
                || settings.update_checks != prev.update_checks
            {
                if settings.theme_mode != prev.theme_mode {
                    crate::apply_window_icon(&app, &settings.theme_mode);
                }
                let app_c = app.clone();
                std::thread::spawn(move || crate::tray::sync_app_trays(&app_c));
            }
            Ok(())
        }
        Err(err) => {
            if autostart_changed {
                let _ = apply_autostart(prev.start_on_login);
            }
            Err(err)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_path(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("srt-settings-test-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        dir.join("settings.json")
    }

    #[test]
    fn missing_file_yields_defaults() {
        let path = tmp_path("missing");
        assert_eq!(load_settings_from(&path), AppSettings::default());
    }

    #[test]
    fn corrupt_json_yields_defaults() {
        let path = tmp_path("corrupt");
        std::fs::write(&path, "not json").unwrap();
        assert_eq!(load_settings_from(&path), AppSettings::default());
    }

    #[test]
    fn round_trip_preserves_all_fields() {
        let path = tmp_path("roundtrip-all");
        let settings = AppSettings {
            start_on_login: true,
            start_hidden: false,
            close_to_tray: true,
            per_app_tray_icons: true,
            scale: 1.25,
            theme_mode: "dark".to_string(),
            background_animation: "static".to_string(),
            update_checks: true,
            dismissed_update_version: "0.4.0".to_string(),
            notes_seen_version: "0.4.1".to_string(),
        };
        save_settings_to(&path, &settings).unwrap();
        assert_eq!(load_settings_from(&path), settings);
    }

    #[test]
    fn out_of_range_scale_is_clamped() {
        let path = tmp_path("scale-clamp");
        std::fs::write(&path, r#"{"scale": 5.0}"#).unwrap();
        assert_eq!(load_settings_from(&path).scale, 1.5);
        std::fs::write(&path, r#"{"scale": 0.1}"#).unwrap();
        assert_eq!(load_settings_from(&path).scale, 0.8);
    }

    #[test]
    fn invalid_theme_mode_falls_back_to_default() {
        let path = tmp_path("theme-invalid");
        std::fs::write(&path, r#"{"theme_mode": "neon"}"#).unwrap();
        assert_eq!(load_settings_from(&path).theme_mode, "system-full");
    }

    #[test]
    fn sudo_systems_theme_modes_round_trip() {
        for mode in ["sudo-systems-dark", "sudo-systems-light"] {
            let path = tmp_path(mode);
            let s = AppSettings {
                theme_mode: mode.to_string(),
                ..AppSettings::default()
            };
            save_settings_to(&path, &s).unwrap();
            assert_eq!(load_settings_from(&path).theme_mode, mode);
        }
    }

    #[test]
    fn invalid_background_animation_falls_back_to_default() {
        let path = tmp_path("bg-anim-invalid");
        std::fs::write(&path, r#"{"background_animation": "warp"}"#).unwrap();
        assert_eq!(load_settings_from(&path).background_animation, "static");
    }

    #[test]
    fn partial_file_gets_sane_defaults() {
        let path = tmp_path("partial-sane");
        std::fs::write(
            &path,
            r#"{"start_on_login": true, "start_hidden": false, "close_to_tray": true}"#,
        )
        .unwrap();
        let loaded = load_settings_from(&path);
        assert_eq!(loaded.scale, 1.0);
        assert_eq!(loaded.theme_mode, "system-full");
        assert_eq!(loaded.background_animation, "static");
    }

    #[test]
    fn partial_json_fills_missing_fields_with_defaults() {
        let path = tmp_path("partial");
        std::fs::write(&path, r#"{"start_on_login": true}"#).unwrap();
        let loaded = load_settings_from(&path);
        assert!(loaded.start_on_login);
        assert!(!loaded.start_hidden);
        assert!(!loaded.close_to_tray);
    }

    #[test]
    fn set_sanitizes_before_persisting() {
        let path = tmp_path("sanitize-on-set");
        let mut settings = AppSettings {
            start_on_login: false,
            start_hidden: false,
            close_to_tray: false,
            per_app_tray_icons: false,
            scale: 9.0,
            theme_mode: "neon".to_string(),
            background_animation: "invalid".to_string(),
            update_checks: true,
            dismissed_update_version: String::new(),
            notes_seen_version: String::new(),
        };
        sanitize_and_save(&mut settings, &path).unwrap();
        let loaded = load_settings_from(&path);
        assert_eq!(loaded.scale, 1.5);
        assert_eq!(loaded.theme_mode, "system-full");
        assert_eq!(loaded.background_animation, "static");
    }

    #[test]
    fn launch_agent_plist_launches_executable_at_load() {
        let plist = render_launch_agent_plist("/Applications/Sandbox-It.app/Contents/MacOS/sandbox-it");
        assert!(plist.contains("<string>com.sandbox-it.app</string>"));
        assert!(plist.contains("/Applications/Sandbox-It.app/Contents/MacOS/sandbox-it"));
        assert!(plist.contains("<key>RunAtLoad</key>"));
        assert!(plist.contains("<true/>"));
    }

    #[test]
    fn launch_agent_plist_escapes_special_chars_in_exe_path() {
        let plist = render_launch_agent_plist("/Applications/S&&B/<x>/sandbox-it");
        assert!(plist.contains("/Applications/S&amp;&amp;B/&lt;x&gt;/sandbox-it"));
    }

    #[test]
    fn autostart_entry_quotes_exec_path() {
        let entry = render_autostart_entry("/opt/My App/sandbox-it");
        assert!(entry.contains("Exec=\"/opt/My App/sandbox-it\""));
        assert!(entry.contains("Name=Sandbox-It"));
        assert!(entry.contains("X-GNOME-Autostart-enabled=true"));
        assert!(entry.contains("Type=Application"));

        let escaped = render_autostart_entry("/opt/$HOME/\"quoted\"/sandbox-it");
        assert!(escaped.contains("Exec=\"/opt/\\$HOME/\\\"quoted\\\"/sandbox-it\""));
    }
}