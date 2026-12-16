use std::path::PathBuf;
use std::process::Command;
use tauri::Manager;

const TARGET_TRIPLE: &str = env!("TAURI_ENV_TARGET_TRIPLE");

pub fn parse_check_env_json(stdout: &str) -> Result<serde_json::Value, String> {
    serde_json::from_str(stdout.trim())
        .map_err(|err| format!("Invalid JSON from srt-sidecar --check-env: {err}"))
}

pub fn pick_first_existing(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates.iter().find(|path| path.is_file()).cloned()
}

pub fn resolve_sidecar_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let mut candidates = Vec::new();
    let triple_name = format!("srt-sidecar-{TARGET_TRIPLE}");

    if let Ok(exec_dir) = app.path().executable_dir() {
        candidates.push(exec_dir.join("srt-sidecar"));
        candidates.push(exec_dir.join(&triple_name));
    }

    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.join("srt-sidecar"));
            candidates.push(parent.join(&triple_name));
        }
    }

    let dev_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("binaries")
        .join(&triple_name);
    candidates.push(dev_path);

    pick_first_existing(&candidates).ok_or_else(|| {
        let searched = candidates
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "srt-sidecar binary not found (searched: {searched}). Run `pnpm build:sidecar` first."
        )
    })
}

pub fn resolve_seccomp_path(app: &tauri::AppHandle) -> Option<PathBuf> {
    #[cfg(not(target_os = "linux"))]
    {
        let _ = app;
        None
    }

    #[cfg(target_os = "linux")]
    {
        let arch = match std::env::consts::ARCH {
            "x86_64" => "x64",
            "aarch64" => "arm64",
            _ => return None,
        };

        let mut candidates = Vec::new();
        if let Ok(res_dir) = app.path().resource_dir() {
            candidates.push(
                res_dir
                    .join("binaries")
                    .join("vendor")
                    .join("seccomp")
                    .join(arch)
                    .join("apply-seccomp"),
            );
        }
        if let Ok(exec_dir) = app.path().executable_dir() {
            candidates.push(
                exec_dir
                    .join("vendor")
                    .join("seccomp")
                    .join(arch)
                    .join("apply-seccomp"),
            );
        }
        candidates.push(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("binaries")
                .join("vendor")
                .join("seccomp")
                .join(arch)
                .join("apply-seccomp"),
        );

        pick_first_existing(&candidates)
    }
}

#[tauri::command]
pub async fn check_env(app: tauri::AppHandle) -> Result<serde_json::Value, String> {
    let sidecar = resolve_sidecar_path(&app)?;
    let _seccomp = resolve_seccomp_path(&app);

    tauri::async_runtime::spawn_blocking(move || {
        let output = Command::new(&sidecar)
            .arg("--check-env")
            .output()
            .map_err(|err| format!("Failed to launch {}: {err}", sidecar.display()))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        if !output.status.success() {
            let detail = if !stderr.trim().is_empty() {
                stderr.trim().to_string()
            } else {
                stdout.trim().to_string()
            };
            return Err(format!(
                "srt-sidecar --check-env exited with {}: {detail}",
                output.status
            ));
        }

        parse_check_env_json(&stdout)
    })
    .await
    .map_err(|err| format!("check_env worker panicked: {err}"))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn test_parse_check_env_json_valid() {
        let raw = r#"{"version":"0.7.0","dependencies":{"errors":[],"warnings":[]},"hostEnvironment":{"platform":"linux"}}"#;
        let parsed = parse_check_env_json(raw).expect("valid JSON should parse");
        assert_eq!(parsed["version"], "0.7.0");
        assert_eq!(parsed["hostEnvironment"]["platform"], "linux");
    }

    #[test]
    fn test_parse_check_env_json_invalid_returns_err() {
        let err = parse_check_env_json("not valid json").expect_err("invalid JSON should fail");
        assert!(
            err.to_lowercase().contains("json"),
            "error should mention json: {err}"
        );
    }

    #[test]
    fn test_resolve_seccomp_prefers_existing_candidate() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let tmp_dir = std::env::temp_dir().join(format!("sandbox-it-seccomp-test-{unique}"));
        fs::create_dir_all(&tmp_dir).unwrap();
        let existing = tmp_dir.join("apply-seccomp");
        fs::write(&existing, b"stub").unwrap();
        let missing = tmp_dir.join("does-not-exist");

        let found = pick_first_existing(&[missing, existing.clone()]);
        let _ = fs::remove_dir_all(&tmp_dir);

        assert_eq!(found, Some(existing));
    }
}
