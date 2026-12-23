use std::path::PathBuf;

const APP_DIR_NAME: &str = "sandbox-it";

pub fn config_dir() -> Result<PathBuf, String> {
    dirs::config_dir()
        .map(|base| base.join(APP_DIR_NAME))
        .ok_or_else(|| "Could not determine user config directory".to_string())
}

pub fn profiles_dir() -> Result<PathBuf, String> {
    Ok(config_dir()?.join("profiles"))
}

pub fn runtime_configs_dir() -> Result<PathBuf, String> {
    Ok(config_dir()?.join("runtime"))
}

pub fn logs_dir() -> Result<PathBuf, String> {
    dirs::data_local_dir()
        .map(|base| base.join(APP_DIR_NAME).join("logs"))
        .ok_or_else(|| "Could not determine user local data directory".to_string())
}

pub fn app_data_dir(profile_id: &str) -> Result<PathBuf, String> {
    dirs::data_local_dir()
        .map(|base| base.join(APP_DIR_NAME).join("app-data").join(profile_id))
        .ok_or_else(|| "Could not determine user local data directory".to_string())
}

pub fn icon_cache_dir() -> Result<PathBuf, String> {
    dirs::data_local_dir()
        .map(|base| base.join(APP_DIR_NAME).join("icons"))
        .ok_or_else(|| "Could not determine user local data directory".to_string())
}

pub fn daemon_socket_path() -> Result<PathBuf, String> {
    #[cfg(target_os = "linux")]
    let base = dirs::runtime_dir().or_else(dirs::cache_dir);

    #[cfg(not(target_os = "linux"))]
    let base = dirs::cache_dir();

    base.map(|dir| dir.join(APP_DIR_NAME).join("daemon.sock"))
        .ok_or_else(|| "Could not determine runtime/cache directory for daemon socket".to_string())
}

/// Directories to search for CLI binaries. On macOS, GUI apps launched from Finder/Dock
/// inherit a minimal `/usr/bin:/bin:/usr/sbin:/sbin` PATH, so append standard Homebrew,
/// MacPorts, and user binary directories.
pub fn effective_path_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(raw) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&raw) {
            if !dir.as_os_str().is_empty() && !dirs.contains(&dir) {
                dirs.push(dir);
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        for extra in ["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin"] {
            let path = PathBuf::from(extra);
            if !dirs.contains(&path) {
                dirs.push(path);
            }
        }
        if let Some(home) = dirs::home_dir() {
            for rel in [".local/bin", ".cargo/bin"] {
                let path = home.join(rel);
                if !dirs.contains(&path) {
                    dirs.push(path);
                }
            }
        }
    }
    dirs
}

/// Whether this platform and app type should isolate per-profile data via `XDG_*_HOME`.
/// Linux always uses XDG; on macOS, only CLI/TUI apps do (native GUI `.app` bundles
/// use `~/Library/...` and break if `HOME`/XDG are redirected).
pub fn uses_xdg_app_data(app_type: crate::profiles::schema::AppType) -> bool {
    use crate::profiles::schema::AppType;
    cfg!(target_os = "linux")
        || (cfg!(target_os = "macos") && matches!(app_type, AppType::Cli | AppType::Tui))
}

/// Apply the augmented `PATH` to spawned child processes on macOS so bare-name
/// Homebrew/MacPorts/Cargo commands work even when Sandbox-It was launched from Finder/Dock.
pub fn apply_effective_path_env(cmd: &mut std::process::Command) {
    #[cfg(target_os = "macos")]
    {
        if let Ok(joined) = std::env::join_paths(effective_path_dirs()) {
            cmd.env("PATH", joined);
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = cmd;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_profile_and_runtime_paths_under_sandbox_it() {
        let profiles = profiles_dir().expect("profiles_dir should succeed");
        let runtime = runtime_configs_dir().expect("runtime_configs_dir should succeed");
        let logs = logs_dir().expect("logs_dir should succeed");
        let app_data = app_data_dir("demo").expect("app_data_dir should succeed");
        let icon_cache = icon_cache_dir().expect("icon_cache_dir should succeed");
        let socket = daemon_socket_path().expect("daemon_socket_path should succeed");

        assert!(
            profiles.ends_with("sandbox-it/profiles"),
            "unexpected profiles dir: {profiles:?}"
        );
        assert!(
            runtime.ends_with("sandbox-it/runtime"),
            "unexpected runtime dir: {runtime:?}"
        );
        assert!(
            logs.ends_with("sandbox-it/logs"),
            "unexpected logs dir: {logs:?}"
        );
        assert!(
            app_data.ends_with("sandbox-it/app-data/demo"),
            "unexpected app_data dir: {app_data:?}"
        );
        assert!(
            icon_cache.ends_with("sandbox-it/icons"),
            "unexpected icon cache dir: {icon_cache:?}"
        );
        assert!(
            socket.ends_with("sandbox-it/daemon.sock"),
            "unexpected socket path: {socket:?}"
        );
    }

    #[test]
    fn test_xdg_app_data_matches_platform_rule() {
        use crate::profiles::schema::AppType;
        if cfg!(target_os = "linux") {
            assert!(uses_xdg_app_data(AppType::Gui), "linux isolates gui via XDG");
            assert!(uses_xdg_app_data(AppType::Tui), "linux isolates tui via XDG");
            assert!(uses_xdg_app_data(AppType::Cli), "linux isolates cli via XDG");
        } else if cfg!(target_os = "macos") {
            assert!(uses_xdg_app_data(AppType::Cli), "macos isolates cli via XDG");
            assert!(uses_xdg_app_data(AppType::Tui), "macos isolates tui via XDG");
            assert!(!uses_xdg_app_data(AppType::Gui), "macos gui keeps ~/Library");
        }
    }
}
