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

pub fn daemon_socket_path() -> Result<PathBuf, String> {
    #[cfg(target_os = "linux")]
    let base = dirs::runtime_dir().or_else(dirs::cache_dir);

    #[cfg(not(target_os = "linux"))]
    let base = dirs::cache_dir();

    base.map(|dir| dir.join(APP_DIR_NAME).join("daemon.sock"))
        .ok_or_else(|| "Could not determine runtime/cache directory for daemon socket".to_string())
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
            socket.ends_with("sandbox-it/daemon.sock"),
            "unexpected socket path: {socket:?}"
        );
    }
}
