use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::paths;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct AppSettings {
    pub start_on_login: bool,
    pub start_hidden: bool,
    pub close_to_tray: bool,
}

fn settings_path() -> Result<PathBuf, String> {
    Ok(paths::config_dir()?.join("settings.json"))
}

pub fn load_settings() -> AppSettings {
    settings_path()
        .map(|p| load_settings_from(&p))
        .unwrap_or_default()
}

pub fn load_settings_from(path: &Path) -> AppSettings {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    save_settings_to(&settings_path()?, settings)
}

pub fn save_settings_to(path: &Path, settings: &AppSettings) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

pub fn render_autostart_entry(exec: &str) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=Sandbox-It\nExec=\"{exec}\"\nComment=Sandbox-It\nX-GNOME-Autostart-enabled=true\nHidden=false\n"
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

#[cfg(not(target_os = "linux"))]
pub fn apply_autostart(_enabled: bool) -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn get_app_settings() -> AppSettings {
    load_settings()
}

#[tauri::command]
pub fn set_app_settings(settings: AppSettings) -> Result<(), String> {
    // Side effect first: if it fails, nothing is persisted and the UI revert stays truthful.
    apply_autostart(settings.start_on_login)?;
    save_settings(&settings)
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
    fn round_trip_preserves_values() {
        let path = tmp_path("roundtrip");
        let settings = AppSettings {
            start_on_login: true,
            start_hidden: false,
            close_to_tray: true,
        };
        save_settings_to(&path, &settings).unwrap();
        assert_eq!(load_settings_from(&path), settings);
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
    fn autostart_entry_quotes_exec_path() {
        let entry = render_autostart_entry("/opt/My App/sandbox-it");
        assert!(entry.contains("Exec=\"/opt/My App/sandbox-it\""));
        assert!(entry.contains("Name=Sandbox-It"));
        assert!(entry.contains("X-GNOME-Autostart-enabled=true"));
        assert!(entry.contains("Type=Application"));
    }
}