use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::fs::File;
#[cfg(unix)]
use std::io::Read;
#[cfg(unix)]
use std::os::unix::io::FromRawFd;

use crate::profiles::schema::{AppProfile, BackendDecl};
#[cfg(target_os = "macos")]
use crate::sessions::macos_proxy_wait_lines;
use crate::sessions::{needs_chromium_proxy_hint, shell_quote};

/// Render and write the declared-backends wrapper, and derive the runtime
/// profile for it. Shared by the GUI launch and headless `--run` paths so both
/// order the runtime write identically: the runtime profile keeps the original
/// command (app-data allowWrite is derived from it, never the wrapper path).
pub struct BackendWrapperLaunch {
    pub script_path: PathBuf,
    pub runtime_profile: AppProfile,
}

/// The directory both sides agree on for the backend log and its failure
/// sentinel: the runtime resolves the sandbox TMPDIR as CLAUDE_CODE_TMPDIR,
/// then CLAUDE_TMPDIR, then /tmp/agents from the sidecar's inherited env — and
/// the GUI spawns the sidecar with that same env, so resolving the same way
/// here keeps host and wrapper in step even when the shell exports those vars.
fn backend_tmpdir() -> PathBuf {
    ["CLAUDE_CODE_TMPDIR", "CLAUDE_TMPDIR"]
        .iter()
        .filter_map(|key| std::env::var(key).ok())
        .find(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp/agents"))
}

pub(crate) fn backend_failfile_path(profile_id: &str) -> PathBuf {
    backend_tmpdir().join(format!("sandbox-it-{profile_id}.backend.log.fails"))
}

/// Ensure the sentinel's parent directory exists (even when filesystem
/// enforcement is disabled and the runtime skips creating it) and remove any
/// stale file from a previous run. Returns `None` when the profile declares no
/// backends so we never touch `/tmp/agents` unnecessarily.
pub(crate) fn prepare_backend_failfile(profile_id: &str, has_backends: bool) -> Option<PathBuf> {
    if !has_backends {
        return None;
    }
    let path = backend_failfile_path(profile_id);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::remove_file(&path);
    Some(path)
}

/// Sanitize a backend name coming from the (sandbox-writable) sentinel: flatten
/// control characters, cap the length, trim. Declared names go through the same
/// function so both sides compare identically.
pub(crate) fn sanitize_backend_name(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(200)
        .collect::<String>()
        .trim()
        .to_string()
}

/// Reads pending backend-failure names and consumes the sentinel. The file is
/// sandbox-writable, so treat it as hostile: open O_NOFOLLOW (a sandboxed
/// symlink must not redirect host writes), require a regular file (a FIFO
/// would block the watcher), and read bounded to 4 KiB. Consumption unlinks
/// the name — never truncate through a possibly-swapped path, and unlink does
/// not follow symlinks; the wrapper recreates the file on its next append.
/// Lossy UTF-8 means invalid bytes are consumed instead of retried every poll.
#[cfg(unix)]
pub(crate) fn read_backend_failures(path: &Path) -> Vec<String> {
    use std::os::unix::ffi::OsStrExt;
    let Ok(cpath) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
        return Vec::new();
    };
    let fd = unsafe {
        libc::open(
            cpath.as_ptr(),
            libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC,
        )
    };
    if fd < 0 {
        return Vec::new();
    }
    let mut file = unsafe { File::from_raw_fd(fd) };
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return Vec::new();
    }
    let mut buf = Vec::new();
    let _ = (&mut file).take(4096).read_to_end(&mut buf);
    if !buf.is_empty() {
        let _ = std::fs::remove_file(path);
    }
    String::from_utf8_lossy(&buf)
        .lines()
        .map(sanitize_backend_name)
        .filter(|name| !name.is_empty())
        .collect()
}

#[cfg(not(unix))]
pub(crate) fn read_backend_failures(_path: &Path) -> Vec<String> {
    Vec::new()
}

/// Sanitize the declared backend names once for allowlist filtering.
pub(crate) fn sanitized_backend_names(declared: &[BackendDecl]) -> Vec<String> {
    declared
        .iter()
        .map(|b| sanitize_backend_name(&b.name))
        .filter(|n| !n.is_empty())
        .collect()
}

/// Consume the sentinel and keep only names matching a declared backend.
pub(crate) fn read_declared_backend_failures(path: &Path, declared: &[BackendDecl]) -> Vec<String> {
    let allowed = sanitized_backend_names(declared);
    read_backend_failures(path)
        .into_iter()
        .filter(|name| allowed.contains(name))
        .collect()
}

/// The declared-backends wrapper: start each backend inside this sandbox in the
/// background (recording its PID), run the frontend, and wait — so the trap
/// kills the backends when the frontend exits or the session is stopped, on
/// every teardown path, not just explicit Stop. Backend output goes to a log in
/// the sandbox's TMPDIR so a broken declaration stays diagnosable without any
/// user-facing message; the runtime overrides TMPDIR to /tmp/agents (or
/// CLAUDE_CODE_TMPDIR) and grants it write access on every platform (default
/// write paths, both seatbelt and bwrap), so the redirect always lands
/// somewhere writable — and if it ever doesn't, the log falls back to
/// /dev/null and the backend still starts.
///
/// A backend that exits unexpectedly while the frontend is still running is
/// reported by name into a sentinel file next to the log (`<log>.fails`),
/// which lives in the same host-visible TMPDIR; the host watcher turns each
/// line into a `backend` activity entry (spec
/// 2026-12-27-backend-failure-activity).
pub fn render_contain_script(profile: &AppProfile) -> String {
    render_contain_script_in(profile, &backend_tmpdir())
}

pub(crate) fn render_contain_script_in(profile: &AppProfile, tmpdir: &Path) -> String {
    // No `set -u`: macOS's bash 3.2 errors on empty-array expansion.
    // `set -m`: each backgrounded backend runner becomes its own process-group
    // leader, so cleanup can kill the backend *and its children* (killing
    // only the recorded PID orphans descendants — observed live under
    // Seatbelt). Job notifications stay off the sidecar's streams (verified).
    let mut script = String::from(
        "#!/usr/bin/env bash\n# Generated by sandbox-it — declared-backends wrapper, do not edit.\nset -m\n",
    );
    let log = format!(
        "{}/sandbox-it-{}.backend.log",
        tmpdir.display(),
        profile.id
    );
    let failfile = format!("{log}.fails");
    // Paths come from env vars: quote them so a quote/$/backtick in the path
    // cannot break the script or inject shell into the wrapper.
    //
    // `run_backend` waits on the backend for the full session lifetime so
    // crashes after the first second are still reported; on clean shutdown,
    // `cleanup()` sends TERM to `run_backend` first so its trap sets `stopping`
    // and exits 0 without writing to `$failfile`.
    script.push_str(&format!(
        "log={}\n: >\"$log\" 2>/dev/null || log=/dev/null\nfailfile={}\n: >\"$failfile\" 2>/dev/null || true\nrun_backend() {{\n  local name=\"$1\"\n  shift\n  local bp=\"\"\n  local stopping=0\n  trap 'stopping=1; [ -n \"$bp\" ] && kill -TERM \"$bp\" 2>/dev/null; exit 0' TERM INT HUP\n  \"$@\" >>\"$log\" 2>&1 &\n  bp=$!\n  wait \"$bp\"\n  [ \"$stopping\" -eq 0 ] && printf '%s\\n' \"$name\" >>\"$failfile\" 2>/dev/null || true\n}}\npids=()\ncleanup() {{\n  [ \"${{#pids[@]}}\" -gt 0 ] || return 0\n  for p in \"${{pids[@]}}\"; do kill -TERM \"$p\" 2>/dev/null; done\n  for p in \"${{pids[@]}}\"; do kill -TERM -- \"-$p\" 2>/dev/null; done\n  sleep 0.5\n  for p in \"${{pids[@]}}\"; do kill -KILL -- \"-$p\" 2>/dev/null; done\n  pids=()\n}}\ntrap cleanup EXIT TERM INT HUP\n",
        shell_quote(&log),
        shell_quote(&failfile)
    ));
    for backend in &profile.backends {
        let quoted: Vec<String> = backend.command.iter().map(|a| shell_quote(a)).collect();
        script.push_str(&format!(
            "run_backend {} {} &\npids+=($!)\n",
            shell_quote(&backend.name),
            quoted.join(" ")
        ));
    }
    let mut frontend: Vec<String> = vec![shell_quote(&profile.target.command)];
    frontend.extend(profile.target.args.iter().map(|a| shell_quote(a)));
    #[cfg(target_os = "macos")]
    if profile.sandbox.allow_browser_process == Some(true) {
        // Chrome's child processes each open their own nested sandbox, which
        // seatbelt forbids; --no-sandbox skips that (the outer seatbelt profile
        // still sandboxes them). The sidecar's own --no-sandbox flag lands on
        // this wrapper and is ignored, so it must be rendered here too.
        // --test-type hides the resulting unsupported-flag infobar.
        frontend.push("--no-sandbox".to_string());
        frontend.push("--test-type".to_string());
    }
    let need_hint = needs_chromium_proxy_hint(
        profile.target.chromium_proxy_hint,
        profile.sandbox.network.disabled != Some(true),
        &profile.target.args,
    );
    #[cfg(target_os = "macos")]
    if need_hint {
        script.push_str(&macos_proxy_wait_lines(&frontend.join(" ")));
        return script;
    }
    #[cfg(not(target_os = "macos"))]
    if need_hint {
        frontend.push("--proxy-server=http://127.0.0.1:3128".to_string());
    }
    script.push_str(&format!("{} &\nfg=$!\nwait \"$fg\"\nexit $?\n", frontend.join(" ")));
    script
}

/// The wrapper embeds the backend's argv (which can carry tokens), so write it
/// 0700 — atomically, and tightening permissions even when the file already
/// exists (OpenOptions::mode only applies at creation, and a stale 0644 .tmp
/// from a prior crash must not survive the rewrite).
pub fn write_wrapper_script(path: &Path, script: &str) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        use std::os::unix::fs::PermissionsExt;
        let tmp = path.with_extension("tmp");
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o700)
            .open(&tmp)?;
        file.set_permissions(std::fs::Permissions::from_mode(0o700))?;
        file.write_all(script.as_bytes())?;
        drop(file);
        std::fs::rename(&tmp, path)?;
        Ok(())
    }
    #[cfg(not(unix))]
    {
        std::fs::write(path, script)
    }
}

pub fn prepare_backend_wrapper(
    profile: &AppProfile,
    runtime_dir: &Path,
) -> Result<BackendWrapperLaunch, String> {
    let script = render_contain_script(profile);
    let script_path = runtime_dir.join(format!("{}.contain.sh", profile.id));
    write_wrapper_script(&script_path, &script).map_err(|err| err.to_string())?;
    let mut runtime_profile = profile.clone();
    if cfg!(target_os = "macos") && runtime_profile.sandbox.network.allow_local_binding.is_none() {
        // Seatbelt blocks loopback bind/connect unless allowLocalBinding is set.
        // Default it on only when the profile didn't choose: an explicit `false`
        // in the Network tab wins.
        runtime_profile.sandbox.network.allow_local_binding = Some(true);
    }
    Ok(BackendWrapperLaunch {
        script_path,
        runtime_profile,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::schema::{
        AppCategory, AppTarget, AppType, FilesystemConfig, LauncherState, NetworkConfig,
        SandboxRuntimeConfig,
    };
    use std::time::Duration;

    fn test_profile() -> AppProfile {
        AppProfile {
            schema_version: 1,
            id: "opencode".to_string(),
            name: "OpenCode".to_string(),
            app_type: AppType::Tui,
            category: AppCategory::AiAgent,
            preset_id: "project-only".to_string(),
            customized: false,
            custom_preset_id: None,
            expert_mode: false,
            inference_servers: None,
            backends: vec![],
            own_data_dirs: vec![],
            own_data_dirs_resolved: vec![],
            use_host_app_data: false,
            icon: None,
            app_id: None,
            target: AppTarget {
                command: "/usr/bin/opencode".to_string(),
                parameters: vec![],
                args: vec!["--model".to_string(), "gpt".to_string()],
                working_dir: Some("~/Projects".to_string()),
                chromium_proxy_hint: false,
            },
            launcher: LauncherState::default(),
            sandbox: SandboxRuntimeConfig {
                capabilities: None,
                network: NetworkConfig {
                    disabled: None,
                    allowed_domains: vec!["api.openai.com:443".to_string()],
                    denied_domains: vec![],
                    ..Default::default()
                },
                filesystem: FilesystemConfig::default(),
                credentials: None,
                seccomp: None,
                ..Default::default()
            },
        }
    }

    #[test]
    fn write_wrapper_script_is_private() {
        let dir = std::env::temp_dir().join("wrapper-write-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("x.contain.sh");
        write_wrapper_script(&path, "#!/usr/bin/env bash\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o700
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_wrapper_script_tightens_existing_permissions() {
        // A pre-existing looser file must end at 0700: the wrapper embeds the
        // backend argv, which can carry tokens. A stale 0644 .tmp from a prior
        // crash must not survive either.
        let dir = std::env::temp_dir().join("wrapper-perm-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("x.contain.sh");
        std::fs::write(&path, "#!/usr/bin/env bash\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
            let tmp = dir.join("x.contain.tmp");
            std::fs::write(&tmp, "stale").unwrap();
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o644)).unwrap();
        }
        write_wrapper_script(&path, "#!/usr/bin/env bash\n# rewritten\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o700
            );
            assert!(!dir.join("x.contain.tmp").exists(), "stale tmp consumed by rename");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn wrapper_script_quotes_and_waits() {
        let mut profile = test_profile();
        profile.backends = vec![BackendDecl {
            name: "b".to_string(),
            command: vec!["backend".to_string(), "it's".to_string()],
        }];
        profile.target.chromium_proxy_hint = true;
        let script = render_contain_script(&profile);
        // Backends are backgrounded with their PID recorded, so the trap can
        // kill them when the frontend exits or the session is stopped — the
        // wrapper must not exec, or backends outlive the app on macOS.
        assert!(
            script.contains("run_backend 'b' 'backend' 'it'\\''s' &\npids+=($!)"),
            "{script}"
        );
        assert!(script.contains("trap cleanup EXIT TERM INT HUP"), "{script}");
        assert!(script.contains("TERM INT HUP"), "{script}");
        assert!(script.contains("wait \"$fg\"\nexit $?"), "{script}");
        assert!(!script.contains("exec "), "{script}");
        // set -m gives each backend its own process group, and cleanup kills
        // the whole group: killing only the recorded PID orphans the backend's
        // own children (observed live: bash -c layer dies, its sleep survives).
        assert!(script.contains("set -m"), "{script}");
        assert!(script.contains("kill -TERM -- \"-$p\""), "{script}");
        assert!(script.contains("kill -KILL -- \"-$p\""), "{script}");
        // Log is truncated per launch and falls back to /dev/null when the
        // path is unwritable, so a denied log never skips the backend.
        assert!(script.contains(": >\"$log\" 2>/dev/null || log=/dev/null"), "{script}");
        #[cfg(target_os = "macos")]
        assert!(
            script.contains("HTTP_PROXY") && script.contains("--proxy-server=http://"),
            "{script}"
        );
        #[cfg(not(target_os = "macos"))]
        assert!(
            script.contains("--proxy-server=http://127.0.0.1:3128 &"),
            "{script}"
        );
    }

    #[test]
    fn wrapper_script_skips_hint_when_unwanted() {
        let mut profile = test_profile();
        profile.sandbox.allow_browser_process = Some(true);
        let script = render_contain_script(&profile);
        assert!(!script.contains("--proxy-server"), "{script}");
        // Browsers skip their nested sandbox only on macOS, where Seatbelt forbids it.
        // --test-type (what ChromeDriver passes) suppresses the resulting
        // "unsupported command-line flag: --no-sandbox" infobar.
        #[cfg(target_os = "macos")]
        assert!(script.contains("--no-sandbox --test-type"), "{script}");
        #[cfg(not(target_os = "macos"))]
        assert!(!script.contains("--no-sandbox"), "{script}");
    }

    #[test]
    fn prepare_backend_wrapper_renders_and_writes() {
        let dir = std::env::temp_dir().join("backend-wrapper-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut profile = test_profile();
        profile.backends = vec![BackendDecl {
            name: "relay".to_string(),
            command: vec!["browse".to_string(), "serve".to_string()],
        }];
        let wrapper = prepare_backend_wrapper(&profile, &dir).unwrap();
        assert_eq!(wrapper.script_path, dir.join("opencode.contain.sh"));
        let script = std::fs::read_to_string(&wrapper.script_path).unwrap();
        assert!(script.contains("run_backend 'relay' 'browse' 'serve' &"), "{script}");
        assert!(script.contains("pids+=($!)"), "{script}");
        assert!(script.contains("wait \"$fg\""), "{script}");
        assert!(script.contains("wait \"$bp\""), "{script}");
        assert!(script.contains("stopping=1"), "{script}");
        assert!(script.contains("sandbox-it-opencode.backend.log.fails"), "{script}");
        // Log/sentinel paths are single-quoted: they come from env vars and
        // must not break the script or inject shell.
        assert!(script.contains("log='"), "{script}");
        assert!(script.contains("failfile='"), "{script}");
        // The runtime profile keeps the original command: app-data allowWrite is
        // derived from it, never from the wrapper path.
        assert_eq!(wrapper.runtime_profile.target.command, profile.target.command);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&wrapper.script_path).unwrap().permissions().mode() & 0o777,
                0o700
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn prepare_and_filter_declared_backend_failures() {
        assert!(prepare_backend_failfile("no-backends", false).is_none());

        let dir = std::env::temp_dir().join("backend-declared-filter-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("fails");
        std::fs::write(&path, "relay\nspoofed\nworker\n").unwrap();
        let declared = vec![
            BackendDecl {
                name: "relay".to_string(),
                command: vec!["true".to_string()],
            },
            BackendDecl {
                name: "worker".to_string(),
                command: vec!["true".to_string()],
            },
        ];
        assert_eq!(
            read_declared_backend_failures(&path, &declared),
            vec!["relay", "worker"]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[cfg(unix)]
    fn backend_failcheck_reports_dead_backend() {
        // End-to-end: a backend that dies instantly is reported by name into
        // the sentinel while the (sleeping) frontend keeps the wrapper alive.
        let dir = std::env::temp_dir().join("backend-failcheck-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut profile = test_profile();
        profile.backends = vec![BackendDecl {
            name: "relay".to_string(),
            command: vec!["false".to_string()],
        }];
        profile.target.command = "sleep".to_string();
        profile.target.args = vec!["3".to_string()];
        let script = render_contain_script_in(&profile, &dir);
        let script_path = dir.join("contain.sh");
        write_wrapper_script(&script_path, &script).unwrap();
        let mut child = std::process::Command::new("bash")
            .arg(&script_path)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let sentinel = dir.join("sandbox-it-opencode.backend.log.fails");
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        let mut content = String::new();
        while std::time::Instant::now() < deadline {
            content = std::fs::read_to_string(&sentinel).unwrap_or_default();
            if content.contains("relay") {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(content.contains("relay"), "{content}");
        let _ = child.kill();
        let _ = child.wait();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[cfg(unix)]
    fn backend_watch_reports_delayed_crash_and_ignores_clean_shutdown() {
        // 1. A backend crashing after >1s is still reported while the app runs.
        let dir = std::env::temp_dir().join("backend-delayed-crash-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut profile = test_profile();
        profile.backends = vec![BackendDecl {
            name: "slow-crash".to_string(),
            command: vec!["sh".to_string(), "-c".to_string(), "sleep 1.2; exit 1".to_string()],
        }];
        profile.target.command = "sleep".to_string();
        profile.target.args = vec!["3".to_string()];
        let script = render_contain_script_in(&profile, &dir);
        let script_path = dir.join("contain.sh");
        write_wrapper_script(&script_path, &script).unwrap();
        let mut child = std::process::Command::new("bash")
            .arg(&script_path)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let sentinel = dir.join("sandbox-it-opencode.backend.log.fails");
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        let mut content = String::new();
        while std::time::Instant::now() < deadline {
            content = std::fs::read_to_string(&sentinel).unwrap_or_default();
            if content.contains("slow-crash") {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(content.contains("slow-crash"), "delayed crash missing: {content}");
        let _ = child.kill();
        let _ = child.wait();
        let _ = std::fs::remove_dir_all(&dir);

        // 2. A healthy backend stopped by cleanup() on clean frontend exit must
        //    not be reported as failed.
        let clean_dir = std::env::temp_dir().join("backend-clean-shutdown-test");
        let _ = std::fs::remove_dir_all(&clean_dir);
        std::fs::create_dir_all(&clean_dir).unwrap();
        let mut clean_profile = test_profile();
        clean_profile.backends = vec![BackendDecl {
            name: "healthy".to_string(),
            command: vec!["sleep".to_string(), "10".to_string()],
        }];
        clean_profile.target.command = "sleep".to_string();
        clean_profile.target.args = vec!["0.2".to_string()];
        let clean_script = render_contain_script_in(&clean_profile, &clean_dir);
        let clean_path = clean_dir.join("contain.sh");
        write_wrapper_script(&clean_path, &clean_script).unwrap();
        let status = std::process::Command::new("bash")
            .arg(&clean_path)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .unwrap();
        assert!(status.success());
        let clean_sentinel = clean_dir.join("sandbox-it-opencode.backend.log.fails");
        let clean_content = std::fs::read_to_string(&clean_sentinel).unwrap_or_default();
        assert!(
            clean_content.trim().is_empty(),
            "clean shutdown must not report failure: {clean_content:?}"
        );
        let _ = std::fs::remove_dir_all(&clean_dir);
    }

    #[test]
    #[cfg(unix)]
    fn sentinel_symlink_is_refused_and_target_untouched() {
        // The sentinel is sandbox-writable: a symlink there must not redirect
        // the host watcher's read/truncate at an arbitrary host file.
        let dir = std::env::temp_dir().join("backend-fails-symlink-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let target = dir.join("victim");
        std::fs::write(&target, b"keep me\n").unwrap();
        let sentinel = dir.join("sentinel.fails");
        std::os::unix::fs::symlink(&target, &sentinel).unwrap();
        assert!(read_backend_failures(&sentinel).is_empty());
        assert_eq!(std::fs::read(&target).unwrap(), b"keep me\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[cfg(unix)]
    fn sentinel_read_is_bounded_and_consumed() {
        let dir = std::env::temp_dir().join("backend-fails-bound-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("fails");
        // One huge unterminated line after a real name: only the first 4096
        // bytes are read, and the name is consumed (unlinked) even on a
        // partial read.
        let mut big = String::from("relay\n");
        big.push_str(&"x".repeat(100_000));
        std::fs::write(&path, big.as_bytes()).unwrap();
        let names = read_backend_failures(&path);
        assert!(names.len() <= 2, "{names:?}");
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn read_backend_failures_consumes_and_sanitizes() {
        let dir = std::env::temp_dir().join("backend-failfile-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("fails");
        // Missing file: nothing to report.
        assert!(read_backend_failures(&path).is_empty());
        std::fs::write(&path, "relay\n\n  spaced  \nctrl\u{1}name\nx").unwrap();
        let names = read_backend_failures(&path);
        assert_eq!(names, vec!["relay", "spaced", "ctrl name", "x"]);
        // Consumed: a second read reports nothing.
        assert!(read_backend_failures(&path).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn prepare_backend_wrapper_binding_default_and_explicit() {
        let dir = std::env::temp_dir().join("backend-binding-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut profile = test_profile();
        profile.backends = vec![BackendDecl {
            name: "relay".to_string(),
            command: vec!["browse".to_string()],
        }];
        profile.sandbox.network.allow_local_binding = None;
        let _wrapper = prepare_backend_wrapper(&profile, &dir).unwrap();
        #[cfg(target_os = "macos")]
        assert_eq!(_wrapper.runtime_profile.sandbox.network.allow_local_binding, Some(true));

        profile.sandbox.network.allow_local_binding = Some(false);
        let _wrapper = prepare_backend_wrapper(&profile, &dir).unwrap();
        #[cfg(target_os = "macos")]
        assert_eq!(_wrapper.runtime_profile.sandbox.network.allow_local_binding, Some(false));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
