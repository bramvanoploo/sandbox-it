use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::profiles::schema::{validate_profile_id, AppProfile, AppType, LauncherState};
use crate::profiles::store::ProfileStore;
use crate::sidecar::resolve_seccomp_path;

pub fn escape_desktop_exec_arg(arg: &str) -> String {
    let needs_quoting = arg.is_empty()
        || arg.chars().any(|c| {
            c.is_whitespace()
                || matches!(
                    c,
                    '"' | '\'' | '\\' | '>' | '<' | '~' | '|' | '&' | ';' | '$' | '*' | '?' | '#'
                        | '('
                        | ')'
                        | '`'
                )
        });
    if !needs_quoting {
        return arg.to_string();
    }

    let mut out = String::with_capacity(arg.len() + 4);
    out.push('"');
    for ch in arg.chars() {
        match ch {
            '"' | '`' | '$' | '\\' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

pub fn render_desktop_entry(profile: &AppProfile, sandbox_it_exe: &Path) -> String {
    let exe_escaped = escape_desktop_exec_arg(&sandbox_it_exe.to_string_lossy());
    let id_escaped = escape_desktop_exec_arg(&profile.id);
    let terminal = matches!(profile.app_type, AppType::Tui | AppType::Cli);
    let clean_name = profile.name.replace(['\r', '\n'], " ");

    let mut lines = vec![
        "[Desktop Entry]".to_string(),
        "Version=1.0".to_string(),
        "Type=Application".to_string(),
        format!("Name={} (Sandboxed)", clean_name.trim()),
        format!("Exec={exe_escaped} --run {id_escaped}"),
        format!("Terminal={terminal}"),
        "StartupNotify=true".to_string(),
        format!("X-Sandbox-It-Profile={}", profile.id),
    ];

    if let Some(icon) = profile.icon.as_deref() {
        let trimmed = icon.replace(['\r', '\n'], "");
        if !trimmed.trim().is_empty() {
            lines.push(format!("Icon={}", trimmed.trim()));
        }
    }

    lines.push(String::new());
    lines.join("\n")
}

fn desktop_file_path(apps_dir: &Path, id: &str) -> Result<PathBuf, String> {
    validate_profile_id(id)?;
    Ok(apps_dir.join(format!("sandbox-it-{id}.desktop")))
}

pub fn install_launcher_in_dir(
    store: &ProfileStore,
    id: &str,
    apps_dir: &Path,
    sandbox_it_exe: &Path,
    seccomp: Option<&Path>,
) -> Result<AppProfile, String> {
    let mut profile = store.get(id)?;
    let desktop_path = desktop_file_path(apps_dir, id)?;

    fs::create_dir_all(apps_dir)
        .map_err(|err| format!("Failed to create {}: {err}", apps_dir.display()))?;

    let content = render_desktop_entry(&profile, sandbox_it_exe);
    fs::write(&desktop_path, content)
        .map_err(|err| format!("Failed to write {}: {err}", desktop_path.display()))?;

    profile.launcher = LauncherState {
        installed: true,
        path: Some(desktop_path.to_string_lossy().into_owned()),
    };

    store.save(&mut profile, seccomp)
}

pub fn remove_launcher_in_dir(
    store: &ProfileStore,
    id: &str,
    apps_dir: &Path,
    seccomp: Option<&Path>,
) -> Result<AppProfile, String> {
    let mut profile = store.get(id)?;
    let desktop_path = desktop_file_path(apps_dir, id)?;

    match fs::remove_file(&desktop_path) {
        Ok(()) => {}
        Err(err) if err.kind() == ErrorKind::NotFound => {}
        Err(err) => {
            return Err(format!(
                "Failed to remove {}: {err}",
                desktop_path.display()
            ))
        }
    }

    profile.launcher = LauncherState {
        installed: false,
        path: None,
    };

    store.save(&mut profile, seccomp)
}

#[cfg(not(target_os = "macos"))]
fn user_applications_dir() -> Result<PathBuf, String> {
    dirs::data_local_dir()
        .map(|d| d.join("applications"))
        .ok_or_else(|| "Could not determine user applications directory".to_string())
}

#[cfg(target_os = "macos")]
fn user_macos_applications_dir() -> Result<PathBuf, String> {
    dirs::home_dir()
        .map(|h| h.join("Applications"))
        .ok_or_else(|| "Could not determine user home directory".to_string())
}

#[tauri::command]
pub async fn install_launcher(app: tauri::AppHandle, id: String) -> Result<AppProfile, String> {
    let seccomp = resolve_seccomp_path(&app);
    tauri::async_runtime::spawn_blocking(move || {
        let store = ProfileStore::from_default_paths()?;
        let exe = std::env::current_exe()
            .map_err(|err| format!("Could not resolve sandbox-it executable path: {err}"))?;

        #[cfg(target_os = "macos")]
        {
            let apps_dir = user_macos_applications_dir()?;
            crate::macos_launcher::install_macos_launcher_in_dir(
                &store,
                &id,
                &apps_dir,
                &exe,
                seccomp.as_deref(),
            )
        }
        #[cfg(not(target_os = "macos"))]
        {
            let apps_dir = user_applications_dir()?;
            install_launcher_in_dir(&store, &id, &apps_dir, &exe, seccomp.as_deref())
        }
    })
    .await
    .map_err(|err| format!("install_launcher worker panicked: {err}"))?
}

/// Remove the profile's launcher (desktop file on Linux, wrapper .app on macOS)
/// if the profile says one is installed. No-op otherwise.
pub fn remove_installed_launcher(
    store: &ProfileStore,
    id: &str,
    seccomp: Option<&Path>,
) -> Result<(), String> {
    let profile = store.get(id)?;
    if !profile.launcher.installed {
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        let apps_dir = user_macos_applications_dir()?;
        crate::macos_launcher::remove_macos_launcher_in_dir(store, id, &apps_dir, seccomp)?;
    }
    #[cfg(not(target_os = "macos"))]
    {
        let apps_dir = user_applications_dir()?;
        remove_launcher_in_dir(store, id, &apps_dir, seccomp)?;
    }
    Ok(())
}

#[tauri::command]
pub async fn remove_launcher(app: tauri::AppHandle, id: String) -> Result<AppProfile, String> {
    let seccomp = resolve_seccomp_path(&app);
    tauri::async_runtime::spawn_blocking(move || {
        let store = ProfileStore::from_default_paths()?;

        #[cfg(target_os = "macos")]
        {
            let apps_dir = user_macos_applications_dir()?;
            crate::macos_launcher::remove_macos_launcher_in_dir(
                &store,
                &id,
                &apps_dir,
                seccomp.as_deref(),
            )
        }
        #[cfg(not(target_os = "macos"))]
        {
            let apps_dir = user_applications_dir()?;
            remove_launcher_in_dir(&store, &id, &apps_dir, seccomp.as_deref())
        }
    })
    .await
    .map_err(|err| format!("remove_launcher worker panicked: {err}"))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::schema::{AppCategory, AppType};
    use crate::profiles::store::CreateProfileInput;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempLauncherEnv {
        root: PathBuf,
    }

    impl TempLauncherEnv {
        fn new(tag: &str) -> Self {
            let unique = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let root = std::env::temp_dir().join(format!("sandbox-it-launcher-{tag}-{unique}"));
            fs::create_dir_all(&root).unwrap();
            Self { root }
        }

        fn store(&self) -> ProfileStore {
            ProfileStore::new(self.root.join("profiles"), self.root.join("runtime"))
        }

        fn apps_dir(&self) -> PathBuf {
            self.root.join("applications")
        }
    }

    impl Drop for TempLauncherEnv {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn make_profile(store: &ProfileStore, name: &str, app_type: AppType) -> AppProfile {
        store
            .create_from_preset(
                CreateProfileInput {
                    id: None,
                    name: name.to_string(),
                    app_type,
                    category: match app_type {
                        AppType::Gui => AppCategory::AudioProduction,
                        AppType::Tui | AppType::Cli => AppCategory::AiAgent,
                    },
                    preset_id: match app_type {
                        AppType::Gui => "offline-studio".to_string(),
                        AppType::Tui | AppType::Cli => "project-only".to_string(),
                    },
                    icon: Some("audacity".to_string()),
                    app_id: None,
                    command: format!("/usr/bin/{}", name.to_lowercase()),
                    parameters: vec![],
                    working_dir: None,
                    chromium_proxy_hint: false,
                    extra_allow_write: vec![],
                    extra_allowed_domains: vec![],
                    extra_capabilities: None,
                    own_data_dirs: vec![],
                    use_host_app_data: false,
                    inference_servers: None,
                    custom_preset_id: None,
                },
                None,
            )
            .unwrap()
    }

    #[test]
    fn test_render_desktop_entry_gui_and_tui_quoting() {
        let env = TempLauncherEnv::new("render");
        let store = env.store();

        let gui = make_profile(&store, "Audacity", AppType::Gui);
        let gui_entry =
            render_desktop_entry(&gui, Path::new("/opt/Sandbox It/bin/sandbox-it"));
        assert!(gui_entry.contains("Type=Application\n"));
        assert!(gui_entry.contains("Name=Audacity (Sandboxed)\n"));
        assert!(gui_entry.contains("Exec=\"/opt/Sandbox It/bin/sandbox-it\" --run audacity\n"));
        assert!(gui_entry.contains("Icon=audacity\n"));
        assert!(gui_entry.contains("Terminal=false\n"));
        assert!(gui_entry.contains("X-Sandbox-It-Profile=audacity\n"));

        let tui = make_profile(&store, "OpenCode", AppType::Tui);
        let tui_entry = render_desktop_entry(&tui, Path::new("/usr/bin/sandbox-it"));
        assert!(tui_entry.contains("Exec=/usr/bin/sandbox-it --run opencode\n"));
        assert!(tui_entry.contains("Terminal=true\n"));
    }

    #[test]
    fn test_install_and_remove_launcher_updates_profile_and_disk() {
        let env = TempLauncherEnv::new("install");
        let store = env.store();
        let apps_dir = env.apps_dir();
        make_profile(&store, "Audacity", AppType::Gui);

        let installed = install_launcher_in_dir(
            &store,
            "audacity",
            &apps_dir,
            Path::new("/usr/bin/sandbox-it"),
            None,
        )
        .expect("install should succeed");

        let desktop_path = apps_dir.join("sandbox-it-audacity.desktop");
        assert!(desktop_path.is_file());
        assert!(installed.launcher.installed);
        assert_eq!(
            installed.launcher.path.as_deref(),
            Some(desktop_path.to_string_lossy().as_ref())
        );

        let removed = remove_launcher_in_dir(&store, "audacity", &apps_dir, None)
            .expect("remove should succeed");
        assert!(!desktop_path.exists());
        assert!(!removed.launcher.installed);
        assert_eq!(removed.launcher.path, None);
    }
}
