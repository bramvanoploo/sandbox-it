use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
#[cfg(target_os = "linux")]
use tauri::Manager;

const TARGET_TRIPLE: &str = env!("TAURI_ENV_TARGET_TRIPLE");
const CHECK_ENV_TIMEOUT: Duration = Duration::from_secs(10);
static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempSettingsFile {
    path: PathBuf,
}

impl TempSettingsFile {
    fn write(value: &serde_json::Value) -> Result<Self, String> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir()
            .join(format!("sandbox-it-check-env-{pid}-{nanos}-{seq}.json"));
        let content = serde_json::to_vec(value)
            .map_err(|err| format!("Failed to serialize check-env settings: {err}"))?;
        fs::write(&path, content)
            .map_err(|err| format!("Failed to write temporary settings {}: {err}", path.display()))?;
        Ok(Self { path })
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempSettingsFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

pub fn build_check_env_settings(seccomp_path: Option<&Path>) -> serde_json::Value {
    let mut cfg = serde_json::json!({
        "network": {
            "allowedDomains": [],
            "deniedDomains": []
        },
        "filesystem": {
            "denyRead": [],
            "allowWrite": [],
            "denyWrite": []
        }
    });

    if let Some(path) = seccomp_path {
        cfg["seccomp"] = serde_json::json!({
            "applyPath": path.to_string_lossy()
        });
    }

    cfg
}

pub fn parse_check_env_json(stdout: &str) -> Result<serde_json::Value, String> {
    let value: serde_json::Value = serde_json::from_str(stdout.trim())
        .map_err(|err| format!("Invalid JSON from srt-sidecar --check-env: {err}"))?;

    let obj = value
        .as_object()
        .ok_or_else(|| "Unexpected JSON from srt-sidecar --check-env: expected object".to_string())?;

    if !obj.get("version").and_then(|v| v.as_str()).is_some() {
        return Err("Invalid --check-env JSON: missing string field `version`".to_string());
    }

    let deps = obj
        .get("dependencies")
        .and_then(|v| v.as_object())
        .ok_or_else(|| "Invalid --check-env JSON: missing object field `dependencies`".to_string())?;
    if !deps.get("errors").and_then(|v| v.as_array()).is_some()
        || !deps.get("warnings").and_then(|v| v.as_array()).is_some()
    {
        return Err(
            "Invalid --check-env JSON: `dependencies` must contain `errors` and `warnings` arrays"
                .to_string(),
        );
    }

    let host_env = obj
        .get("hostEnvironment")
        .and_then(|v| v.as_object())
        .ok_or_else(|| {
            "Invalid --check-env JSON: missing object field `hostEnvironment`".to_string()
        })?;
    if !host_env.get("platform").and_then(|v| v.as_str()).is_some() {
        return Err(
            "Invalid --check-env JSON: missing string field `hostEnvironment.platform`".to_string(),
        );
    }

    Ok(value)
}

pub fn pick_first_existing(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates.iter().find(|path| path.is_file()).cloned()
}

pub fn sidecar_candidates(exe_dir: Option<&Path>, manifest_dir: &Path) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    let triple_name = format!("srt-sidecar-{TARGET_TRIPLE}");

    if let Some(parent) = exe_dir {
        candidates.push(parent.join("srt-sidecar"));
        candidates.push(parent.join(&triple_name));
    }

    candidates.push(manifest_dir.join("binaries").join(&triple_name));
    candidates
}

#[cfg(target_os = "linux")]
pub fn seccomp_candidates(
    res_dir: Option<&Path>,
    exe_dir: Option<&Path>,
    manifest_dir: &Path,
    arch: &str,
) -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    if let Some(res) = res_dir {
        candidates.push(
            res.join("binaries")
                .join("vendor")
                .join("seccomp")
                .join(arch)
                .join("apply-seccomp"),
        );
    }

    if let Some(exe) = exe_dir {
        candidates.push(
            exe.join("vendor")
                .join("seccomp")
                .join(arch)
                .join("apply-seccomp"),
        );
        candidates.push(
            exe.join("binaries")
                .join("vendor")
                .join("seccomp")
                .join(arch)
                .join("apply-seccomp"),
        );
    }

    candidates.push(
        manifest_dir
            .join("binaries")
            .join("vendor")
            .join("seccomp")
            .join(arch)
            .join("apply-seccomp"),
    );

    candidates
}

pub fn resolve_sidecar_path_headless() -> Result<PathBuf, String> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf));
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let candidates = sidecar_candidates(exe_dir.as_deref(), &manifest_dir);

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

pub fn resolve_sidecar_path(_app: &tauri::AppHandle) -> Result<PathBuf, String> {
    resolve_sidecar_path_headless()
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

        let res_dir = app.path().resource_dir().ok();
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(Path::to_path_buf));
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

        let candidates = seccomp_candidates(
            res_dir.as_deref(),
            exe_dir.as_deref(),
            &manifest_dir,
            arch,
        );
        pick_first_existing(&candidates)
    }
}

pub fn run_command_with_timeout(
    program: &Path,
    args: &[&str],
    timeout: Duration,
) -> Result<Output, String> {
    let mut child = Command::new(program)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("Failed to launch {}: {err}", program.display()))?;

    let stdout_handle = child.stdout.take().map(|mut pipe| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = pipe.read_to_end(&mut buf);
            buf
        })
    });

    let stderr_handle = child.stderr.take().map(|mut pipe| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = pipe.read_to_end(&mut buf);
            buf
        })
    });

    let deadline = Instant::now() + timeout;
    let status: ExitStatus = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    if let Some(h) = stdout_handle {
                        let _ = h.join();
                    }
                    if let Some(h) = stderr_handle {
                        let _ = h.join();
                    }
                    return Err(format!(
                        "{} timed out after {} ms",
                        program.display(),
                        timeout.as_millis()
                    ));
                }
                std::thread::sleep(Duration::from_millis(15));
            }
            Err(err) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("Failed waiting for {}: {err}", program.display()));
            }
        }
    };

    let stdout = stdout_handle
        .and_then(|h| h.join().ok())
        .unwrap_or_default();
    let stderr = stderr_handle
        .and_then(|h| h.join().ok())
        .unwrap_or_default();

    Ok(Output {
        status,
        stdout,
        stderr,
    })
}

#[tauri::command]
pub async fn check_env(app: tauri::AppHandle) -> Result<serde_json::Value, String> {
    let sidecar = resolve_sidecar_path(&app)?;
    let seccomp = resolve_seccomp_path(&app);

    tauri::async_runtime::spawn_blocking(move || {
        let settings_json = build_check_env_settings(seccomp.as_deref());
        let temp_settings = TempSettingsFile::write(&settings_json)?;
        let settings_arg = temp_settings.path().to_string_lossy().into_owned();

        let output = run_command_with_timeout(
            &sidecar,
            &["--check-env", "--settings", &settings_arg],
            CHECK_ENV_TIMEOUT,
        )?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        if !output.status.success() {
            let detail = if !stderr.trim().is_empty() {
                stderr.trim().to_string()
            } else {
                stdout.trim().to_string()
            };
            return if detail.is_empty() {
                Err(format!("srt-sidecar --check-env exited with {}", output.status))
            } else {
                Err(format!(
                    "srt-sidecar --check-env exited with {}: {detail}",
                    output.status
                ))
            };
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

    #[test]
    fn test_parse_check_env_json_rejects_missing_required_fields() {
        let err = parse_check_env_json("{}").expect_err("empty object must fail validation");
        assert!(
            err.contains("version")
                || err.contains("dependencies")
                || err.contains("hostEnvironment"),
            "unexpected error: {err}"
        );

        let partial = r#"{"version":"0.7.0","dependencies":{}}"#;
        assert!(parse_check_env_json(partial).is_err());
    }

    #[test]
    fn test_build_check_env_settings_includes_seccomp_apply_path() {
        let with_seccomp = build_check_env_settings(Some(std::path::Path::new(
            "/usr/lib/sandbox-it/binaries/vendor/seccomp/x64/apply-seccomp",
        )));
        assert_eq!(
            with_seccomp["seccomp"]["applyPath"],
            "/usr/lib/sandbox-it/binaries/vendor/seccomp/x64/apply-seccomp"
        );
        assert!(with_seccomp["network"]["allowedDomains"].is_array());
        assert!(with_seccomp["filesystem"]["denyRead"].is_array());

        let without_seccomp = build_check_env_settings(None);
        assert!(without_seccomp.get("seccomp").is_none());
    }

    #[test]
    fn test_sidecar_candidates_prefer_exe_dir_without_user_local_bin() {
        let exe_dir = PathBuf::from("/opt/sandbox-it/bin");
        let manifest_dir = PathBuf::from("/src/sandbox-it/src-tauri");
        let candidates = sidecar_candidates(Some(&exe_dir), &manifest_dir);
        assert_eq!(candidates[0], exe_dir.join("srt-sidecar"));
        assert!(candidates
            .iter()
            .all(|p| !p.to_string_lossy().contains(".local/bin")));
    }

    #[test]
    fn test_run_command_with_timeout_kills_hung_process() {
        let err = run_command_with_timeout(
            std::path::Path::new("/bin/sleep"),
            &["5"],
            std::time::Duration::from_millis(100),
        )
        .expect_err("sleeping process should time out");
        assert!(
            err.to_lowercase().contains("timed out"),
            "expected timeout error, got: {err}"
        );
    }
}
