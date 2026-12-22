//! Headless e2e harness: exercises the real sandbox path end to end —
//! throwaway profile -> `run_headless_profile` -> real sidecar -> real
//! Seatbelt/bwrap -> declared backend lifecycle. Skips gracefully when the
//! sidecar binary is not built.

use std::path::{Path, PathBuf};
use std::process::Command;

use sandbox_it_lib::paths;

const EXIT_CODE: i32 = 7;

fn sidecar_available() -> bool {
    sandbox_it_lib::sidecar::resolve_sidecar_path_headless().is_ok()
}

fn read_ps_commands() -> String {
    let out = Command::new("ps")
        .args(["-ax", "-o", "command="])
        .output()
        .expect("ps should run");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Poll up to 3s for zero processes whose command line contains `needle`.
fn wait_no_processes(needle: &str) -> bool {
    for _ in 0..12 {
        if !read_ps_commands().contains(needle) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    false
}

fn find_backend_log(id: &str) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(tmpdir) = std::env::var("TMPDIR") {
        candidates.push(PathBuf::from(tmpdir));
    }
    candidates.push(PathBuf::from("/tmp"));
    candidates.push(PathBuf::from("/private/tmp"));
    // The sidecar overrides TMPDIR to /tmp/agents inside the sandbox.
    candidates.push(PathBuf::from("/tmp/agents"));
    for dir in candidates {
        let log = dir.join(format!("sandbox-it-{id}.backend.log"));
        if log.is_file() {
            return Some(log);
        }
    }
    None
}

/// Removes throwaway artifacts even when the test panics.
struct CleanupGuard(Vec<PathBuf>);

impl Drop for CleanupGuard {
    fn drop(&mut self) {
        for path in &self.0 {
            let _ = if path.is_dir() {
                std::fs::remove_dir_all(path)
            } else {
                std::fs::remove_file(path)
            };
        }
    }
}

#[test]
fn headless_run_starts_backend_and_reaps_it_on_exit() {
    if !sidecar_available() {
        eprintln!("skip: srt-sidecar binary not built (run `pnpm build:sidecar`)");
        return;
    }

    let id = format!("e2e-{}", std::process::id());
    let profiles_dir = paths::profiles_dir().expect("profiles dir");
    let runtime_dir = paths::runtime_configs_dir().expect("runtime dir");
    let profile_path = profiles_dir.join(format!("{id}.json"));
    let wrapper_path = runtime_dir.join(format!("{id}.contain.sh"));
    let runtime_cfg_path = runtime_dir.join(format!("{id}.sandbox.json"));
    let app_data = paths::app_data_dir(&id).expect("app data dir");

    std::fs::create_dir_all(&profiles_dir).expect("profiles dir exists");
    let tmpdir = std::env::var("TMPDIR").unwrap_or_else(|_| "/tmp".into());
    let profile = serde_json::json!({
        "schemaVersion": 1,
        "id": id,
        "name": "E2E Harness",
        "appType": "cli",
        "category": "cli-tool",
        "presetId": "strict",
        // target.args is derived from target.parameters on save (sync_profile_invariants).
        // The frontend waits for the backend's marker (bounded ~3s) before
        // exiting: an instant `exit 7` races backend startup — the teardown
        // trap can kill the backend before its echo lands (lost on macos-26
        // arm64 CI). If the backend never starts, the wait expires and the
        // log assertion below fails exactly as before.
        "target": {
            "command": "/bin/bash",
            "parameters": [{
                "flag": "-c",
                "value": format!(
                    "for i in $(seq 1 60); do grep -q e2e-backend-started \"${{TMPDIR:-/tmp}}/sandbox-it-{id}.backend.log\" 2>/dev/null && break; sleep 0.05; done; exit 7"
                ),
            }],
        },
        "backends": [
            {
                "name": "sleeper",
                // argv[0] carries the unique test id so the orphan scan can
                // match this backend's sleep process and nothing else.
                "command": [
                    "/bin/bash",
                    "-c",
                    format!("echo e2e-backend-started; exec -a srt-e2e-sleeper-{id} sleep 300"),
                ],
            }
        ],
        "sandbox": { "network": {}, "filesystem": { "allowWrite": [tmpdir] } },
    });
    assert!(
        !profile_path.exists(),
        "refusing to overwrite an existing profile: {}",
        profile_path.display()
    );
    std::fs::write(&profile_path, profile.to_string()).expect("write throwaway profile");

    let mut guard_paths = vec![
        profile_path.clone(),
        wrapper_path.clone(),
        runtime_cfg_path.clone(),
        app_data.clone(),
    ];
    let log_name = format!("sandbox-it-{id}.backend.log");
    if let Ok(tmpdir) = std::env::var("TMPDIR") {
        guard_paths.push(PathBuf::from(tmpdir).join(&log_name));
    }
    guard_paths.push(Path::new("/tmp").join(&log_name));
    guard_paths.push(Path::new("/private/tmp").join(&log_name));
    guard_paths.push(Path::new("/tmp/agents").join(&log_name));
    let _guard = CleanupGuard(guard_paths);

    let code = sandbox_it_lib::bridge::run_headless_profile(&id);

    assert_eq!(code, EXIT_CODE, "exit code must propagate through wrapper wait");

    // Wrapper rendered 0700.
    assert!(wrapper_path.is_file(), "wrapper script was not rendered");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&wrapper_path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o700, "wrapper must be 0700, got {mode:o}");
    }

    // Backend actually started inside the sandbox.
    let log = find_backend_log(&id).expect("backend log not found in tmp candidates");
    let log_text = std::fs::read_to_string(&log).expect("read backend log");
    assert!(
        log_text.contains("e2e-backend-started"),
        "backend did not start; log: {log_text}"
    );

    // Orphan check: backend AND its children are gone (the bug hand-testing
    // found: leader-only kill orphans descendants). The needle is the unique
    // argv[0] of the backend's sleep, so unrelated processes can't match.
    assert!(
        wait_no_processes(&format!("srt-e2e-sleeper-{id}")),
        "backend process tree survived the run (orphaned)"
    );

    // Guard cleans up on drop; verify nothing survived (success path).
    drop(_guard);
    for path in [&profile_path, &wrapper_path, &runtime_cfg_path, &app_data] {
        assert!(
            !path.exists(),
            "leftover artifact after cleanup: {}",
            path.display()
        );
    }
    assert!(find_backend_log(&id).is_none(), "backend log survived cleanup");
}