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
    let mut profile = remove_launcher_files(store, id, apps_dir)?;
    store.save(&mut profile, seccomp)
}

/// Remove the desktop file without persisting state. The profile-delete path
/// uses this: the profile is removed right after, so the interactive save
/// would be redundant I/O — and a failed save there would block the delete.
pub(crate) fn remove_launcher_files(
    store: &ProfileStore,
    id: &str,
    apps_dir: &Path,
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

    Ok(profile)
}

#[cfg(not(target_os = "macos"))]
fn user_applications_dir() -> Result<PathBuf, String> {
    dirs::data_local_dir()
        .map(|d| d.join("applications"))
        .ok_or_else(|| "Could not determine user applications directory".to_string())
}

#[cfg(target_os = "macos")]
fn user_applications_dir() -> Result<PathBuf, String> {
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
            let apps_dir = user_applications_dir()?;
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
/// without persisting state — the profile-delete path uses it, and the profile
/// goes right after. `apps_dir` defaults to the user's applications dir; tests
/// inject a temp dir so this dispatch is exercised end to end. The underlying
/// removers treat a missing file as success, so this is safe to call
/// unconditionally — a stale launcher file with a wrong `installed` flag still
/// gets cleaned via its stored path.
pub(crate) fn remove_profile_launcher(
    store: &ProfileStore,
    id: &str,
    apps_dir: Option<&Path>,
) -> Result<(), String> {
    let apps_dir = match apps_dir {
        Some(dir) => dir.to_path_buf(),
        None => user_applications_dir()?,
    };
    #[cfg(target_os = "macos")]
    {
        crate::macos_launcher::remove_macos_launcher_files(store, id, &apps_dir)?;
    }
    #[cfg(not(target_os = "macos"))]
    {
        remove_launcher_files(store, id, &apps_dir)?;
    }
    Ok(())
}

/// Platform dispatch for interactive launcher removal: resolve the user
/// applications dir, then remove via the platform remover (state is saved —
/// the profile stays).
fn remove_launchers_in_user_apps(
    store: &ProfileStore,
    id: &str,
    seccomp: Option<&Path>,
) -> Result<AppProfile, String> {
    let apps_dir = user_applications_dir()?;
    #[cfg(target_os = "macos")]
    {
        crate::macos_launcher::remove_macos_launcher_in_dir(store, id, &apps_dir, seccomp)
    }
    #[cfg(not(target_os = "macos"))]
    {
        remove_launcher_in_dir(store, id, &apps_dir, seccomp)
    }
}

#[tauri::command]
pub async fn remove_launcher(app: tauri::AppHandle, id: String) -> Result<AppProfile, String> {
    let seccomp = resolve_seccomp_path(&app);
    tauri::async_runtime::spawn_blocking(move || {
        let store = ProfileStore::from_default_paths()?;
        remove_launchers_in_user_apps(&store, &id, seccomp.as_deref())
    })
    .await
    .map_err(|err| format!("remove_launcher worker panicked: {err}"))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::schema::{AppCategory, AppType};
    use crate::test_support::{profile_input, TempDir};

    fn make_profile(store: &ProfileStore, name: &str, app_type: AppType) -> AppProfile {
        let mut input = profile_input(name);
        input.app_type = app_type;
        input.category = match app_type {
            AppType::Gui => AppCategory::AudioProduction,
            AppType::Tui | AppType::Cli => AppCategory::AiAgent,
        };
        input.preset_id = match app_type {
            AppType::Gui => "offline-studio".to_string(),
            AppType::Tui | AppType::Cli => "project-only".to_string(),
        };
        input.icon = Some("audacity".to_string());
        input.command = format!("/usr/bin/{}", name.to_lowercase());
        store.create_from_preset(input, None).unwrap()
    }

    #[test]
    fn test_render_desktop_entry_gui_and_tui_quoting() {
        let env = TempDir::new("render");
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
        let env = TempDir::new("install");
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
