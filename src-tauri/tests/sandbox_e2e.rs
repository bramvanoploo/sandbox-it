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

#[cfg(unix)]
#[test]
fn control_fd_live_update_succeeds_with_chromium_proxy_hint() {
    use std::fs::File;
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::io::FromRawFd;
    use std::os::unix::process::CommandExt;

    if !sidecar_available() {
        eprintln!("skip: srt-sidecar binary not built (run `pnpm build:sidecar`)");
        return;
    }

    let sidecar_path = sandbox_it_lib::sidecar::resolve_sidecar_path_headless()
        .expect("sidecar path resolved");

    let mut profile: sandbox_it_lib::profiles::schema::AppProfile = serde_json::from_value(
        serde_json::json!({
            "schemaVersion": 1,
            "id": format!("e2e-ctrl-{}", std::process::id()),
            "name": "Chromium Control E2E",
            "appType": "gui",
            "category": "web-browser",
            "presetId": "safe-browsing",
            "target": {
                "command": "/bin/sleep",
                "parameters": [{ "flag": "5" }],
                "chromiumProxyHint": true,
            },
            "sandbox": {
                "network": {
                    "allowedDomains": ["example.com:443"],
                    "deniedDomains": [],
                },
                "filesystem": {
                    "denyRead": [],
                    "allowWrite": [],
                    "denyWrite": [],
                },
            },
        }),
    )
    .expect("deserialize throwaway profile");

    let tmp_path = std::env::temp_dir().join(format!(
        "sandbox-it-e2e-ctrl-{}.sandbox.json",
        std::process::id()
    ));
    let initial_cfg = sandbox_it_lib::profiles::store::runtime_config_for(&profile, None);
    assert_eq!(
        initial_cfg.network.allow_unauthenticated_http_proxy,
        Some(true)
    );
    std::fs::write(&tmp_path, serde_json::to_vec(&initial_cfg).unwrap())
        .expect("write runtime settings");
    let _guard = CleanupGuard(vec![tmp_path.clone()]);

    let (events_r, events_w) =
        sandbox_it_lib::sessions::create_pipe_pair().expect("create events pipe");
    let (control_r, control_w) =
        sandbox_it_lib::sessions::create_pipe_pair().expect("create control pipe");

    let mut cmd = Command::new(&sidecar_path);
    cmd.args([
        "--settings",
        &tmp_path.to_string_lossy(),
        "--events-fd",
        "3",
        "--control-fd",
        "4",
        "--",
        "/bin/sleep",
        "5",
    ])
    .stdin(std::process::Stdio::null())
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::null());

    unsafe {
        cmd.pre_exec(sandbox_it_lib::sessions::sidecar_pipe_preexec(
            events_w, control_r, events_r, control_w, true,
        ));
    }

    let mut child = cmd.spawn().expect("spawn srt-sidecar");
    unsafe {
        libc::close(events_w);
        libc::close(control_r);
    }

    let mut events = BufReader::new(unsafe { File::from_raw_fd(events_r) });
    let mut control = unsafe { File::from_raw_fd(control_w) };

    let mut saw_ready = false;
    let mut saw_config_updated = false;
    let mut line = String::new();
    while events.read_line(&mut line).unwrap_or(0) > 0 {
        let trimmed = line.trim();
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) {
            match val.get("type").and_then(|v| v.as_str()) {
                Some("ready") if !saw_ready => {
                    saw_ready = true;
                    profile
                        .sandbox
                        .network
                        .allowed_domains
                        .push("allowed.example:443".to_string());
                    let next_cfg =
                        sandbox_it_lib::profiles::store::runtime_config_for(&profile, None);
                    writeln!(control, "{}", serde_json::to_string(&next_cfg).unwrap())
                        .expect("write control-fd config update");
                    control.flush().expect("flush control-fd");
                }
                Some("config_updated") => {
                    saw_config_updated = true;
                    break;
                }
                Some("config_error") => {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("sidecar rejected live control-fd update: {trimmed}");
                }
                _ => {}
            }
        }
        line.clear();
    }

    let _ = child.kill();
    let _ = child.wait();

    assert!(saw_ready, "sidecar never emitted ready event");
    assert!(
        saw_config_updated,
        "sidecar never emitted config_updated after live control-fd update"
    );
}