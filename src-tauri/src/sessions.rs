use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

#[cfg(unix)]
use std::os::unix::io::{FromRawFd, RawFd};
#[cfg(unix)]
use std::os::unix::process::CommandExt;

use crate::activity::{
    now_iso_timestamp, parse_sidecar_event, ActivityEntry, ActivityKind, ActivityOutcome,
    ActivityStore, ParsedSidecarEvent, RotatedLogWriter,
};
use crate::profiles::custom_presets::CustomPresetStore;
use crate::profiles::schema::{
    entry_path, literal_if_glob, AppCategory, AppProfile, FilesystemPathEntry, NetworkConfig,
};
use crate::profiles::store::ProfileStore;
use crate::sidecar::{resolve_seccomp_path, resolve_sidecar_path};

const MAX_LOG_FILE_BYTES: u64 = 2 * 1024 * 1024;
const ACTIVITY_FLUSH_WINDOW: Duration = Duration::from_millis(150);

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SessionMode {
    Sandboxed,
    Bypassed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SessionSummary {
    pub profile_id: String,
    pub profile_name: String,
    pub pid: u32,
    pub mode: SessionMode,
    pub preset_id: String,
    pub started_at: String,
    pub blocked_count: usize,
}

pub enum BridgeCommand {
    ControlLine(String),
    Stop,
}

pub enum SessionControl {
    Pipe(Sender<String>),
    Bridge(Sender<BridgeCommand>),
}

pub struct ActiveSession {
    pub summary: SessionSummary,
    pub control: Option<SessionControl>,
    pub runtime_profile: AppProfile,
    pub session_id: u64,
    /// Start stamp captured at registration, so stop_session can tell a reused
    /// PID apart from the process it launched. `None` on platforms without
    /// a reliable stamp.
    pub pid_stamp: Option<String>,
}

#[derive(Default)]
struct PendingActivityFlush {
    batch: Vec<ActivityEntry>,
    scheduled: bool,
    emit_sessions: bool,
}

pub struct SessionManager {
    sessions: Arc<Mutex<HashMap<String, ActiveSession>>>,
    activity: Arc<Mutex<ActivityStore>>,
    log_writers: Arc<Mutex<RotatedLogWriter>>,
    pending_activity: Arc<Mutex<PendingActivityFlush>>,
    next_session_id: Arc<Mutex<u64>>,
    keep_sessions_on_exit: Arc<std::sync::atomic::AtomicBool>,
}

impl Default for SessionManager {
    fn default() -> Self {
        Self {
            sessions: Arc::new(Mutex::new(HashMap::new())),
            activity: Arc::new(Mutex::new(ActivityStore::default())),
            log_writers: Arc::new(Mutex::new(RotatedLogWriter::default())),
            pending_activity: Arc::new(Mutex::new(PendingActivityFlush::default())),
            next_session_id: Arc::new(Mutex::new(1)),
            keep_sessions_on_exit: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }
}

impl SessionManager {
    pub fn set_keep_sessions_on_exit(&self, keep: bool) {
        self.keep_sessions_on_exit
            .store(keep, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn keep_sessions_on_exit(&self) -> bool {
        self.keep_sessions_on_exit
            .load(std::sync::atomic::Ordering::Relaxed)
    }
}

/// Drops the reserved launch placeholder on any early-return error path; the
/// success path overwrites it with the real session, so forget the guard there.
struct ReservationGuard<'a> {
    sessions: &'a Arc<Mutex<HashMap<String, ActiveSession>>>,
    profile_id: String,
    session_id: u64,
}

impl Drop for ReservationGuard<'_> {
    fn drop(&mut self) {
        let mut sessions = self.sessions.lock().unwrap();
        if sessions
            .get(&self.profile_id)
            .map(|s| s.session_id == self.session_id)
            .unwrap_or(false)
        {
            sessions.remove(&self.profile_id);
        }
    }
}

fn session_summary(profile: &AppProfile, pid: u32) -> SessionSummary {
    SessionSummary {
        profile_id: profile.id.clone(),
        profile_name: profile.name.clone(),
        pid,
        mode: SessionMode::Sandboxed,
        preset_id: profile.preset_id.clone(),
        started_at: now_iso_timestamp(),
        blocked_count: 0,
    }
}

/// Identity stamp for a PID, so a reused PID is never mistaken for the
/// process we launched. Linux: /proc/<pid>/stat starttime (field 22).
/// macOS: `ps -o lstart=` (invariant full timestamp at 1-second resolution;
/// unlike `start=`, its format never changes as the process ages past 24h).
#[cfg(target_os = "linux")]
fn process_start_stamp(pid: u32) -> Option<String> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let close = stat.rfind(')')?;
    let fields: Vec<&str> = stat[close + 1..].split_whitespace().collect();
    fields.get(19).map(|s| s.to_string())
}

#[cfg(target_os = "macos")]
fn process_start_stamp(pid: u32) -> Option<String> {
    let out = std::process::Command::new("ps")
        .args(["-o", "lstart=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    let stamp = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if stamp.is_empty() {
        None
    } else {
        Some(stamp)
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn process_start_stamp(_pid: u32) -> Option<String> {
    None
}

#[cfg(unix)]
fn pid_alive(pid: u32) -> bool {
    let rc = unsafe { libc::kill(pid as libc::pid_t, 0) };
    rc == 0
}

pub fn expand_tilde_working_dir(raw: Option<&str>, home_dir: Option<&Path>) -> Option<PathBuf> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed == "~" {
        return home_dir.map(Path::to_path_buf);
    }
    if let Some(rest) = trimmed.strip_prefix("~/") {
        return home_dir.map(|h| h.join(rest));
    }
    Some(PathBuf::from(trimmed))
}

pub fn prepare_app_data_env(
    profile_id: &str,
    app_type: crate::profiles::schema::AppType,
    use_host_app_data: bool,
    cmd: &mut Command,
) {
    if !crate::paths::uses_xdg_app_data(app_type) || use_host_app_data {
        return;
    }
    if let Ok(base) = crate::paths::app_data_dir(profile_id) {
        let dirs = [
            ("XDG_CONFIG_HOME", base.join("config")),
            ("XDG_DATA_HOME", base.join("data")),
            ("XDG_STATE_HOME", base.join("state")),
            ("XDG_CACHE_HOME", base.join("cache")),
        ];
        for (var, path) in dirs {
            if std::fs::create_dir_all(&path).is_ok() {
                cmd.env(var, path);
            }
        }
    }
}

pub fn build_sidecar_args(
    settings_path: &Path,
    profile: &AppProfile,
    events_fd: Option<i32>,
    control_fd: Option<i32>,
) -> Vec<String> {
    let mut args = vec![
        "--settings".to_string(),
        settings_path.to_string_lossy().into_owned(),
    ];

    if let Some(fd) = events_fd {
        args.push("--events-fd".to_string());
        args.push(fd.to_string());
    }
    if let Some(fd) = control_fd {
        args.push("--control-fd".to_string());
        args.push(fd.to_string());
    }

    args.push("--".to_string());
    args.push(profile.target.command.clone());
    args.extend(profile.target.args.iter().cloned());

    #[cfg(target_os = "macos")]
    if profile.sandbox.allow_browser_process == Some(true) {
        // Chrome's child processes each open their own nested sandbox, which
        // seatbelt forbids; --no-sandbox skips that (the outer seatbelt profile
        // still sandboxes them). --test-type (what ChromeDriver passes) hides
        // the resulting "unsupported command-line flag" infobar.
        args.push("--no-sandbox".to_string());
        args.push("--test-type".to_string());
    }
    args
}

pub fn format_host_port(host: &str, port: u16) -> String {
    if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}

#[cfg(unix)]
pub fn create_pipe_pair() -> Result<(RawFd, RawFd), String> {
    let mut fds = [0 as libc::c_int; 2];
    if unsafe { libc::pipe(fds.as_mut_ptr()) } != 0 {
        return Err(format!(
            "Failed to create OS pipe: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok((fds[0], fds[1]))
}

/// pre_exec body shared by the GUI and headless launch paths: events end on fd 3,
/// control end on fd 4. Fds at or below 4 are the dups the sidecar inherits and
/// must survive; only leftovers above 4 get closed.
#[cfg(unix)]
pub fn sidecar_pipe_preexec(
    events_w: RawFd,
    mut control_r: RawFd,
    events_r: RawFd,
    control_w: RawFd,
    pdeathsig: bool,
) -> impl FnMut() -> std::io::Result<()> {
    move || unsafe {
        // Avoid clobbering control_r if it was allocated on fd 3 before dup2(events_w, 3).
        if control_r == 3 {
            let moved = libc::fcntl(control_r, libc::F_DUPFD, 5);
            if moved < 0 {
                return Err(std::io::Error::last_os_error());
            }
            libc::close(control_r);
            control_r = moved;
        }
        if libc::dup2(events_w, 3) < 0 {
            return Err(std::io::Error::last_os_error());
        }
        if libc::dup2(control_r, 4) < 0 {
            return Err(std::io::Error::last_os_error());
        }
        let _ = libc::fcntl(3, libc::F_SETFD, 0);
        let _ = libc::fcntl(4, libc::F_SETFD, 0);
        if events_w > 4 {
            libc::close(events_w);
        }
        if control_r > 4 {
            libc::close(control_r);
        }
        if events_r > 4 {
            libc::close(events_r);
        }
        if control_w > 4 {
            libc::close(control_w);
        }
        #[cfg(target_os = "linux")]
        if pdeathsig {
            // Reap the sidecar if the launching wrapper dies unexpectedly.
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
        }
        #[cfg(not(target_os = "linux"))]
        let _ = pdeathsig;
        Ok(())
    }
}

pub(crate) fn needs_chromium_proxy_hint(
    chromium_proxy_hint: bool,
    network_filtered: bool,
    args: &[String],
) -> bool {
    chromium_proxy_hint
        && network_filtered
        && !args.iter().any(|a| a.starts_with("--proxy-server"))
}

#[cfg(target_os = "macos")]
const MACOS_PROXY_WRAPPER_SCRIPT: &str = r#"p="${HTTP_PROXY#*@}"; p="${p%/}"; if [ -n "$p" ]; then exec "$0" "$@" "--proxy-server=http://${p#http://}"; else exec "$0" "$@"; fi"#;

#[cfg(target_os = "macos")]
pub(crate) fn macos_proxy_wait_lines(frontend_quoted: &str) -> String {
    format!(
        "SRT_P=\"${{HTTP_PROXY:-}}\"\nSRT_P=\"${{SRT_P#*@}}\"\nSRT_P=\"${{SRT_P%/}}\"\nif [ -n \"$SRT_P\" ]; then\n  {frontend_quoted} \"--proxy-server=http://${{SRT_P#http://}}\" &\nelse\n  {frontend_quoted} &\nfi\nfg=$!\nwait \"$fg\"\nexit $?\n"
    )
}

/// On macOS, `srt`'s `mux-proxy` binds an ephemeral port and exports `HTTP_PROXY`.
/// Wrap the target command so it resolves `--proxy-server` from `HTTP_PROXY` at launch
/// rather than hardcoding Linux's fixed `:3128` socat port.
#[cfg(target_os = "macos")]
pub(crate) fn wrap_macos_chromium_proxy_command(
    command: &str,
    args: &[String],
) -> (String, Vec<String>) {
    let mut wrapped_args = vec![
        "-c".to_string(),
        MACOS_PROXY_WRAPPER_SCRIPT.to_string(),
        command.to_string(),
    ];
    wrapped_args.extend(args.iter().cloned());
    ("/bin/sh".to_string(), wrapped_args)
}

/// Apply the Chromium/Electron `--proxy-server` hint appropriately per platform:
/// Linux appends fixed `:3128` (in-sandbox socat bridge); macOS wraps with `/bin/sh`
/// to read the runtime's ephemeral `HTTP_PROXY` port at exec time.
pub(crate) fn apply_chromium_proxy_hint(
    command: &str,
    args: &[String],
    chromium_proxy_hint: bool,
    network_filtered: bool,
) -> (String, Vec<String>) {
    if !needs_chromium_proxy_hint(chromium_proxy_hint, network_filtered, args) {
        return (command.to_string(), args.to_vec());
    }
    #[cfg(target_os = "macos")]
    {
        wrap_macos_chromium_proxy_command(command, args)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let mut next = args.to_vec();
        next.push("--proxy-server=http://127.0.0.1:3128".to_string());
        (command.to_string(), next)
    }
}

pub(crate) fn shell_quote(arg: &str) -> String {
    format!("'{}'", arg.replace('\'', "'\\''"))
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
/// A backend that is not running ~1 s after launch (missing command, instant
/// crash) is reported by name into a sentinel file next to the log
/// (`<log>.fails`), which lives in the same host-visible TMPDIR; the host
/// watcher turns each line into a `backend` activity entry (spec
/// 2026-12-27-backend-failure-activity).
pub fn render_contain_script(profile: &AppProfile) -> String {
    // No `set -u`: macOS's bash 3.2 errors on empty-array expansion.
    // `set -m`: each backgrounded backend becomes its own process-group
    // leader, so cleanup can kill the backend *and its children* (killing
    // only the recorded PID orphans descendants — observed live under
    // Seatbelt). Job notifications stay off the sidecar's streams (verified).
    let mut script = String::from(
        "#!/usr/bin/env bash\n# Generated by sandbox-it — declared-backends wrapper, do not edit.\nset -m\n",
    );
    let log = format!(
        "{}/sandbox-it-{}.backend.log",
        backend_tmpdir().display(),
        profile.id
    );
    let failfile = format!("{log}.fails");
    // Paths come from env vars: quote them so a quote/$/backtick in the path
    // cannot break the script or inject shell into the wrapper.
    script.push_str(&format!(
        "log={}\n: >\"$log\" 2>/dev/null || log=/dev/null\nfailfile={}\n: >\"$failfile\" 2>/dev/null || true\nbackend_failcheck() {{\n  sleep 1\n  kill -0 \"$1\" 2>/dev/null || printf '%s\\n' \"$2\" >>\"$failfile\" 2>/dev/null || true\n}}\npids=()\nfailpids=()\ncleanup() {{\n  [ \"${{#pids[@]}}\" -gt 0 ] || [ \"${{#failpids[@]}}\" -gt 0 ] || return 0\n  for p in \"${{pids[@]}}\" \"${{failpids[@]}}\"; do kill -TERM -- \"-$p\" 2>/dev/null; done\n  sleep 0.5\n  for p in \"${{pids[@]}}\" \"${{failpids[@]}}\"; do kill -KILL -- \"-$p\" 2>/dev/null; done\n  pids=()\n  failpids=()\n}}\ntrap cleanup EXIT TERM INT\n",
        shell_quote(&log),
        shell_quote(&failfile)
    ));
    for backend in &profile.backends {
        let quoted: Vec<String> = backend.command.iter().map(|a| shell_quote(a)).collect();
        // The failcheck's own PID is tracked too: cleanup must kill it, or a
        // failcheck that wakes after the wrapper exited writes the dead backend's
        // name into the *next* session's sentinel — a false report.
        script.push_str(&format!(
            "{} >>\"$log\" 2>&1 &\npids+=($!)\nbackend_failcheck \"$!\" {} &\nfailpids+=($!)\n",
            quoted.join(" "),
            shell_quote(&backend.name)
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

/// Render and write the declared-backends wrapper, and derive the runtime
/// profile for it. Shared by the GUI launch and headless `--run` paths so both
/// order the runtime write identically: the runtime profile keeps the original
/// command (app-data allowWrite is derived from it, never the wrapper path).
pub struct BackendWrapperLaunch {
    pub script_path: PathBuf,
    pub runtime_profile: AppProfile,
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

/// Sanitize a backend name coming from the (sandbox-writable) sentinel: flatten
/// control characters, cap the length, trim. Declared names go through the same
/// function so both sides compare identically.
fn sanitize_backend_name(name: &str) -> String {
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
fn read_backend_failures(path: &Path) -> Vec<String> {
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
fn read_backend_failures(_path: &Path) -> Vec<String> {
    Vec::new()
}

/// Polls the wrapper's failure sentinel while this exact session runs; each
/// name matching a declared backend becomes an informational `backend` activity
/// entry. Keyed on the session id, so a stop+relaunch ends the old watcher
/// immediately. Exits when the entry is gone or its id changed.
fn spawn_backend_failure_watch(
    app: &AppHandle,
    profile_id: &str,
    session_id: u64,
    backend_names: Vec<String>,
    failfile: PathBuf,
) {
    let app_c = app.clone();
    let pid = profile_id.to_string();
    let names: Vec<String> = backend_names
        .iter()
        .map(|n| sanitize_backend_name(n))
        .filter(|n| !n.is_empty())
        .collect();
    std::thread::spawn(move || {
        let manager = app_c.state::<SessionManager>();
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let current = manager
                .sessions
                .lock()
                .unwrap()
                .get(&pid)
                .map(|s| s.session_id);
            if current != Some(session_id) {
                return; // stopped, exited, or relaunched
            }
            for name in read_backend_failures(&failfile) {
                // The sentinel is writable from inside the sandbox, so only
                // declared backend names count.
                if !names.contains(&name) {
                    continue;
                }
                manager.record_synthetic_activity(
                    &app_c,
                    &pid,
                    ActivityOutcome::Info,
                    ActivityKind::Backend,
                    name.clone(),
                    Some(format!(
                        "Backend '{name}' was not running ~1s after launch — check its command in Launch → Backends"
                    )),
                );
            }
        }
    });
}

fn prepare_command_with_target(
    program: &str,
    args: &[String],
    working_dir: Option<&str>,
) -> Command {
    let mut cmd = Command::new(program);
    cmd.args(args);
    if let Some(dir) = expand_tilde_working_dir(working_dir, dirs::home_dir().as_deref()) {
        if dir.is_dir() {
            cmd.current_dir(dir);
        }
    }
    crate::paths::apply_effective_path_env(&mut cmd);
    cmd
}

fn serialize_runtime_control_config(
    profile: &AppProfile,
    seccomp: Option<&Path>,
) -> Option<String> {
    let cfg = crate::profiles::store::runtime_config_for(profile, seccomp);
    serde_json::to_string(&cfg).ok()
}

impl SessionManager {
    fn allocate_session_id(&self) -> u64 {
        let mut guard = self.next_session_id.lock().unwrap();
        let id = *guard;
        *guard += 1;
        id
    }

    pub fn list_sessions(&self) -> Vec<SessionSummary> {
        let sessions = self.sessions.lock().unwrap();
        let activity = self.activity.lock().unwrap();

        let mut list: Vec<SessionSummary> = sessions
            .values()
            .map(|s| {
                let mut summary = s.summary.clone();
                summary.blocked_count = activity.blocked_count(&summary.profile_id);
                summary
            })
            .collect();

        list.sort_by(|a, b| b.started_at.cmp(&a.started_at));
        list
    }

    /// (allowed, blocked) count sums for the per-app tray counts line —
    /// matches the Activity tab badge (all kinds, summed counts).
    pub fn activity_counts(&self, profile_id: &str) -> (usize, usize) {
        let activity = self.activity.lock().unwrap();
        activity.outcome_sums(profile_id)
    }

    pub fn list_activity(&self, profile_id: &str) -> Vec<ActivityEntry> {
        self.activity.lock().unwrap().list(profile_id)
    }

    pub fn clear_activity(&self, profile_id: &str) {
        self.activity.lock().unwrap().clear(profile_id);
        self.log_writers.lock().unwrap().remove(profile_id);
        self.pending_activity
            .lock()
            .unwrap()
            .batch
            .retain(|entry| entry.profile_id != profile_id);
    }

    fn emit_sessions_and_refresh_trays(&self, app: &AppHandle, per_app_throttled: bool) {
        let _ = app.emit("sandbox-it://sessions-changed", self.list_sessions());
        // Per-app icons: lifecycle changes sync unthrottled (stop+relaunch must
        // not desync); blocked-event bursts throttle with a trailing flush.
        // sync_app_trays rebuilds the visible global icon itself
        // (teardown branch), so no separate global refresh is needed.
        if per_app_throttled {
            crate::tray::sync_app_trays_throttled(app);
        } else {
            crate::tray::sync_app_trays(app);
        }
    }

    fn enqueue_activity_emit(&self, app: &AppHandle, entry: ActivityEntry, emit_sessions: bool) {
        {
            let mut state = self.pending_activity.lock().unwrap();
            if let Some(existing) = state.batch.iter_mut().find(|e| e.id == entry.id) {
                *existing = entry;
            } else {
                state.batch.push(entry);
            }
            if emit_sessions {
                state.emit_sessions = true;
            }
            if state.scheduled {
                return;
            }
            state.scheduled = true;
        }
        let app_c = app.clone();
        let pending_ref = Arc::clone(&self.pending_activity);
        let writers_ref = Arc::clone(&self.log_writers);
        std::thread::spawn(move || {
            std::thread::sleep(ACTIVITY_FLUSH_WINDOW);
            let (batch, should_emit_sessions) = {
                let mut state = pending_ref.lock().unwrap();
                let batch = std::mem::take(&mut state.batch);
                let should_emit_sessions = std::mem::take(&mut state.emit_sessions);
                state.scheduled = false;
                (batch, should_emit_sessions)
            };
            writers_ref.lock().unwrap().flush_all();
            if !batch.is_empty() {
                let _ = app_c.emit("sandbox-it://activity-batch", batch);
            }
            if should_emit_sessions {
                let manager = app_c.state::<SessionManager>();
                manager.emit_sessions_and_refresh_trays(&app_c, true);
            }
        });
    }

    pub fn record_synthetic_activity(
        &self,
        app: &AppHandle,
        profile_id: &str,
        outcome: ActivityOutcome,
        kind: ActivityKind,
        target: String,
        reason: Option<String>,
    ) {
        let ts = now_iso_timestamp();
        let entry = ActivityEntry {
            id: 0,
            profile_id: profile_id.to_string(),
            timestamp: ts.clone(),
            last_seen: ts,
            count: 1,
            outcome,
            kind,
            read_blocked: false,
            target,
            reason,
            rule: None,
            raw_line: String::new(),
        };
        let pushed = self.activity.lock().unwrap().push(entry);
        if let Ok(logs_dir) = crate::paths::logs_dir() {
            let mut writers = self.log_writers.lock().unwrap();
            let _ = writers.append(
                profile_id,
                &logs_dir.join(format!("{profile_id}.jsonl")),
                &pushed,
                MAX_LOG_FILE_BYTES,
            );
            writers.flush_all();
        }
        let _ = app.emit("sandbox-it://activity-batch", vec![pushed]);
    }

    pub fn handle_sidecar_line(&self, app: &AppHandle, profile_id: &str, line: &str) {
        match parse_sidecar_event(profile_id, line) {
            ParsedSidecarEvent::Activity(entry) => {
                let pushed = self.activity.lock().unwrap().push(entry);
                if let Ok(logs_dir) = crate::paths::logs_dir() {
                    let _ = self.log_writers.lock().unwrap().append(
                        profile_id,
                        &logs_dir.join(format!("{profile_id}.jsonl")),
                        &pushed,
                        MAX_LOG_FILE_BYTES,
                    );
                }
                let is_blocked = pushed.outcome == ActivityOutcome::Blocked;
                self.enqueue_activity_emit(app, pushed, is_blocked);
            }
            ParsedSidecarEvent::Exit { code, signal } => {
                let msg = match (code, signal) {
                    (Some(c), _) => format!("Exited (code {c})"),
                    (None, Some(sig)) => format!("Exited (signal {sig})"),
                    _ => "Exited".to_string(),
                };
                self.record_synthetic_activity(
                    app,
                    profile_id,
                    ActivityOutcome::Info,
                    ActivityKind::Session,
                    msg,
                    None,
                );
            }
            ParsedSidecarEvent::Ignore => {}
        }
    }

    fn send_control_line(&self, profile_id: &str, line: String) {
        let sessions = self.sessions.lock().unwrap();
        if let Some(session) = sessions.get(profile_id) {
            match &session.control {
                Some(SessionControl::Pipe(tx)) => {
                    let _ = tx.send(line);
                }
                Some(SessionControl::Bridge(tx)) => {
                    let _ = tx.send(BridgeCommand::ControlLine(line));
                }
                None => {}
            }
        }
    }

    pub fn remove_session_if_id(&self, app: &AppHandle, profile_id: &str, session_id: u64) {
        let removed = {
            let mut sessions = self.sessions.lock().unwrap();
            if sessions
                .get(profile_id)
                .map(|s| s.session_id == session_id)
                .unwrap_or(false)
            {
                sessions.remove(profile_id);
                true
            } else {
                false
            }
        };

        if removed {
            self.emit_sessions_and_refresh_trays(app, false);
            crate::exit_if_idle(app);
        }
    }

    pub fn register_bridge_session(
        &self,
        app: &AppHandle,
        profile: AppProfile,
        pid: u32,
        cmd_tx: Sender<BridgeCommand>,
        failfile: PathBuf,
    ) -> u64 {
        let session_id = self.allocate_session_id();
        let summary = session_summary(&profile, pid);

        self.sessions.lock().unwrap().insert(
            profile.id.clone(),
            ActiveSession {
                summary,
                control: Some(SessionControl::Bridge(cmd_tx)),
                runtime_profile: profile.clone(),
                session_id,
                pid_stamp: process_start_stamp(pid),
            },
        );
        // Headless `--run` bridges here instead of going through
        // launch_sandboxed, so the backend-failure watch is wired separately
        // (spec 2026-12-27-backend-failure-activity). The `--run` CLI resolved
        // the sentinel path (its env may differ from the daemon's) and removed
        // any stale file before spawning the sidecar, so the watch uses that
        // exact path.
        if !profile.backends.is_empty() {
            spawn_backend_failure_watch(
                app,
                &profile.id,
                session_id,
                profile.backends.iter().map(|b| b.name.clone()).collect(),
                failfile,
            );
        }
        self.emit_sessions_and_refresh_trays(app, false);
        session_id
    }

    pub fn launch_sandboxed(
        &self,
        app: &AppHandle,
        profile: AppProfile,
    ) -> Result<SessionSummary, String> {
        if profile.backends.is_empty() {
            return self.launch_sandboxed_with_target(app, profile, None);
        }
        // Declared backends join the app inside one sandbox (design doc 2026-12-22).
        // Guard before writing: relaunching a running profile must not rewrite the
        // live session's wrapper script.
        if let Some(err) = self.already_running_error(&profile) {
            return Err(err);
        }
        let runtime_dir = crate::paths::runtime_configs_dir()?;
        let wrapper = prepare_backend_wrapper(&profile, &runtime_dir)?;
        // Drop a previous run's sentinel so the watcher only reports this run.
        let failfile = backend_failfile_path(&profile.id);
        let _ = std::fs::remove_file(&failfile);
        let summary = self.launch_sandboxed_with_target(
            app,
            wrapper.runtime_profile,
            Some((wrapper.script_path.display().to_string(), Vec::new())),
        )?;
        // The entry exists (launch just returned); if a concurrent stop removed
        // it, u64::MAX never matches and the watcher exits at once.
        let session_id = self
            .sessions
            .lock()
            .unwrap()
            .get(&profile.id)
            .map(|s| s.session_id)
            .unwrap_or(u64::MAX);
        spawn_backend_failure_watch(
            app,
            &profile.id,
            session_id,
            profile.backends.iter().map(|b| b.name.clone()).collect(),
            failfile,
        );
        Ok(summary)
    }

    fn already_running_error(&self, profile: &AppProfile) -> Option<String> {
        let sessions = self.sessions.lock().unwrap();
        sessions.get(&profile.id).map(|s| {
            format!(
                "{} is already running (PID {}). Stop it first.",
                profile.name, s.summary.pid
            )
        })
    }

    /// Launch with a different command than the stored profile targets — used by
    /// declared backends, which launch through their wrapper. The stored profile
    /// stays the original; the runtime copy may carry ephemeral flags (e.g. macOS
    /// allowLocalBinding), and only the sidecar's command changes, so no profile
    /// file is written for the override.
    pub fn launch_sandboxed_with_target(
        &self,
        app: &AppHandle,
        mut profile: AppProfile,
        launch_target: Option<(String, Vec<String>)>,
    ) -> Result<SessionSummary, String> {
        // Reserve the slot under one lock so two concurrent launches can't both
        // pass the check and orphan the first sidecar.
        let session_id = self.allocate_session_id();
        {
            let mut sessions = self.sessions.lock().unwrap();
            if let Some(existing) = sessions.get(&profile.id) {
                return Err(format!(
                    "{} is already running (PID {}). Stop it first.",
                    profile.name, existing.summary.pid
                ));
            }
            sessions.insert(
                profile.id.clone(),
                ActiveSession {
                    summary: session_summary(&profile, 0),
                    control: None,
                    runtime_profile: profile.clone(),
                    session_id,
                    pid_stamp: None,
                },
            );
        }
        let _reservation = ReservationGuard {
            sessions: &self.sessions,
            profile_id: profile.id.clone(),
            session_id,
        };

        // Ensure runtime .sandbox.json is fresh with resolved seccomp path.
        // Declared-backend launches pass an ephemeral runtime target/profile (e.g.
        // allowLocalBinding: true on macOS) and must never mutate the stored profile.
        let seccomp = resolve_seccomp_path(app);
        let store = ProfileStore::from_default_paths()?;
        if launch_target.is_some() {
            store.write_runtime_only(&profile, seccomp.as_deref())?;
        } else {
            profile = store.save(&mut profile, seccomp.as_deref())?;
        }

        let sidecar_path = resolve_sidecar_path(app)?;
        let runtime_path = crate::paths::runtime_configs_dir()?
            .join(format!("{}.sandbox.json", profile.id));

        #[cfg(not(unix))]
        {
            let _ = (sidecar_path, runtime_path);
            return Err("Live pipe session launching is currently supported on Unix (Linux/macOS) only".to_string());
        }

        #[cfg(unix)]
        {
            let (events_r, events_w) = create_pipe_pair()?;
            let (control_r, control_w) = create_pipe_pair()?;

            let mut sidecar_profile = profile.clone();
            match launch_target {
                // Declared backends: the sidecar runs the wrapper; the frontend's
                // proxy hint is applied inside the wrapper's exec, not here.
                Some((command, args)) => {
                    sidecar_profile.target.command = command;
                    sidecar_profile.target.args = args;
                }
                None => {
                    let (cmd_str, cmd_args) = apply_chromium_proxy_hint(
                        &sidecar_profile.target.command,
                        &sidecar_profile.target.args,
                        sidecar_profile.target.chromium_proxy_hint,
                        sidecar_profile.sandbox.network.disabled != Some(true),
                    );
                    sidecar_profile.target.command = cmd_str;
                    sidecar_profile.target.args = cmd_args;
                }
            }

            let args = build_sidecar_args(&runtime_path, &sidecar_profile, Some(3), Some(4));
            let mut cmd = Command::new(&sidecar_path);
            cmd.args(&args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::piped());
            prepare_app_data_env(&profile.id, profile.app_type, profile.use_host_app_data, &mut cmd);
            crate::paths::apply_effective_path_env(&mut cmd);

            if let Some(dir) = expand_tilde_working_dir(
                profile.target.working_dir.as_deref(),
                dirs::home_dir().as_deref(),
            ) {
                if dir.is_dir() {
                    cmd.current_dir(dir);
                }
            }

            unsafe {
                // GUI-launched sessions omit PR_SET_PDEATHSIG so "Quit Tray" keeps them alive.
                cmd.pre_exec(sidecar_pipe_preexec(
                    events_w, control_r, events_r, control_w, false,
                ));
            }

            let (spawn_tx, spawn_rx) = mpsc::channel::<Result<u32, String>>();
            let (registered_tx, registered_rx) = mpsc::channel::<()>();
            let app_clone = app.clone();
            let profile_id = profile.id.clone();

            // Spawn + events reader + child reaper on a dedicated long-lived thread
            std::thread::spawn(move || {
                let mut child: Child = match cmd.spawn() {
                    Ok(c) => c,
                    Err(err) => {
                        unsafe {
                            libc::close(events_r);
                            libc::close(events_w);
                            libc::close(control_r);
                            libc::close(control_w);
                        }
                        let _ = spawn_tx.send(Err(format!("Failed to start srt-sidecar: {err}")));
                        return;
                    }
                };

                // Reaper closes child ends of pipes
                unsafe {
                    libc::close(events_w);
                    libc::close(control_r);
                }

                let pid = child.id();
                let stderr_lines = Arc::new(Mutex::new(VecDeque::<String>::with_capacity(12)));
                let stderr_handle = child.stderr.take().map(|pipe| {
                    let buf = Arc::clone(&stderr_lines);
                    std::thread::spawn(move || {
                        let reader = BufReader::new(pipe);
                        for line in reader.lines().map_while(Result::ok) {
                            let trimmed = line.trim();
                            if trimmed.is_empty() {
                                continue;
                            }
                            let mut guard = buf.lock().unwrap();
                            if guard.len() >= 12 {
                                guard.pop_front();
                            }
                            guard.push_back(trimmed.to_string());
                        }
                    })
                });

                if spawn_tx.send(Ok(pid)).is_err() || registered_rx.recv().is_err() {
                    unsafe {
                        libc::close(events_r);
                    }
                    let _ = child.kill();
                    let _ = child.wait();
                    return;
                }

                let file = unsafe { File::from_raw_fd(events_r) };
                let reader = BufReader::new(file);
                let manager = app_clone.state::<SessionManager>();
                for line in reader.lines().map_while(Result::ok) {
                    manager.handle_sidecar_line(&app_clone, &profile_id, &line);
                }
                let exit_status = child.wait().ok();
                if let Some(handle) = stderr_handle {
                    let _ = handle.join();
                }

                let failed = exit_status.map(|s| !s.success()).unwrap_or(true);
                if failed {
                    let tail: Vec<String> = stderr_lines.lock().unwrap().iter().cloned().collect();
                    if !tail.is_empty() {
                        manager.record_synthetic_activity(
                            &app_clone,
                            &profile_id,
                            ActivityOutcome::Info,
                            ActivityKind::Session,
                            "Process error output".to_string(),
                            Some(tail.join(" | ")),
                        );
                    }
                }

                manager.remove_session_if_id(&app_clone, &profile_id, session_id);
            });

            let pid = match spawn_rx.recv() {
                Ok(Ok(pid)) => pid,
                Ok(Err(err)) => return Err(err),
                Err(_) => return Err("Failed to start srt-sidecar: spawn thread exited".to_string()),
            };

            let (ctrl_tx, ctrl_rx) = mpsc::channel::<String>();

            let summary = session_summary(&profile, pid);

            self.sessions.lock().unwrap().insert(
                profile.id.clone(),
                ActiveSession {
                    summary: summary.clone(),
                    control: Some(SessionControl::Pipe(ctrl_tx)),
                    runtime_profile: profile.clone(),
                    session_id,
                    pid_stamp: process_start_stamp(pid),
                },
            );
            std::mem::forget(_reservation);

            // Control writer thread
            std::thread::spawn(move || {
                let mut file = unsafe { File::from_raw_fd(control_w) };
                while let Ok(line) = ctrl_rx.recv() {
                    if writeln!(file, "{line}").is_err() || file.flush().is_err() {
                        break;
                    }
                }
            });

            let _ = registered_tx.send(());

            self.emit_sessions_and_refresh_trays(app, false);
            Ok(summary)
        }
    }

    pub fn stop_session(&self, app: &AppHandle, profile_id: &str) -> Result<(), String> {
        let (pid, pid_stamp, session_id, bridge_stop) = {
            let sessions = self.sessions.lock().unwrap();
            let Some(s) = sessions.get(profile_id) else {
                return Ok(());
            };
            let stop_tx = match &s.control {
                Some(SessionControl::Bridge(tx)) => Some(tx.clone()),
                _ => None,
            };
            (s.summary.pid, s.pid_stamp.clone(), s.session_id, stop_tx)
        };

        if let Some(tx) = bridge_stop {
            let _ = tx.send(BridgeCommand::Stop);
        }

        #[cfg(unix)]
        {
            // Never signal a PID whose identity no longer matches the process
            // launched: the OS may have reused it for an unrelated process.
            let still_ours = pid == 0
                || pid_stamp.is_none()
                || process_start_stamp(pid) == pid_stamp;
            if !still_ours {
                self.remove_session_if_id(app, profile_id, session_id);
                return Ok(());
            }
            if pid > 0 {
                // Backends are children of the wrapper (reparented under the
                // app), so a stop must kill the whole session tree, not just
                // the sidecar pid — on macOS Seatbelt there is no container
                // teardown to reap orphans. Re-derive the tree before each
                // signal round so a stale snapshot is never killed.
                for p in &session_tree(pid) {
                    unsafe {
                        libc::kill(*p as libc::pid_t, libc::SIGTERM);
                    }
                }
                for _ in 0..20 {
                    let gone = {
                        let sessions = self.sessions.lock().unwrap();
                        sessions
                            .get(profile_id)
                            .map(|s| s.session_id != session_id)
                            .unwrap_or(true)
                    };
                    if gone || !pid_alive(pid) {
                        self.remove_session_if_id(app, profile_id, session_id);
                        return Ok(());
                    }
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                // Still present: re-verify identity, then escalate on a fresh tree.
                if pid_stamp.is_some() && process_start_stamp(pid) != pid_stamp {
                    self.remove_session_if_id(app, profile_id, session_id);
                    return Ok(());
                }
                for p in &session_tree(pid) {
                    unsafe {
                        libc::kill(*p as libc::pid_t, libc::SIGKILL);
                    }
                }
                let mut stopped = false;
                for _ in 0..20 {
                    let gone = {
                        let sessions = self.sessions.lock().unwrap();
                        sessions
                            .get(profile_id)
                            .map(|s| s.session_id != session_id)
                            .unwrap_or(true)
                    };
                    if gone
                        || !pid_alive(pid)
                        || (pid_stamp.is_some() && process_start_stamp(pid) != pid_stamp)
                    {
                        stopped = true;
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                if !stopped {
                    return Err(format!(
                        "{} did not stop after SIGKILL — close it manually and retry",
                        profile_id
                    ));
                }
            }
            self.remove_session_if_id(app, profile_id, session_id);
            return Ok(());
        }

        #[cfg(not(unix))]
        {
            for _ in 0..20 {
                if !self.sessions.lock().unwrap().contains_key(profile_id) {
                    return Ok(());
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            self.sessions.lock().unwrap().remove(profile_id);
            self.emit_sessions_and_refresh_trays(app, false);
            crate::exit_if_idle(app);
            Ok(())
        }
    }

    pub fn stop_all_gui_sessions(&self, app: &AppHandle) {
        let gui_profile_ids: Vec<String> = {
            let sessions = self.sessions.lock().unwrap();
            sessions
                .iter()
                .filter_map(|(id, s)| match &s.control {
                    Some(SessionControl::Bridge(_)) => None,
                    Some(SessionControl::Pipe(_)) | None => Some(id.clone()),
                })
                .collect()
        };

        for profile_id in gui_profile_ids {
            let _ = self.stop_session(app, &profile_id);
        }
    }

    pub fn restart_unprotected(
        &self,
        app: &AppHandle,
        profile_id: &str,
    ) -> Result<SessionSummary, String> {
        self.stop_session(app, profile_id)?;
        let profile = ProfileStore::from_default_paths()?.get(profile_id)?;

        let mut cmd = prepare_command_with_target(
            &profile.target.command,
            &profile.target.args,
            profile.target.working_dir.as_deref(),
        );
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        let mut child = cmd.spawn().map_err(|err| {
            format!(
                "Failed to launch {} without sandbox: {err}",
                profile.target.command
            )
        })?;

        let pid = child.id();
        let session_id = self.allocate_session_id();
        let summary = SessionSummary {
            profile_id: profile.id.clone(),
            profile_name: profile.name.clone(),
            pid,
            mode: SessionMode::Bypassed,
            preset_id: profile.preset_id.clone(),
            started_at: now_iso_timestamp(),
            blocked_count: 0,
        };

        self.sessions.lock().unwrap().insert(
            profile.id.clone(),
            ActiveSession {
                summary: summary.clone(),
                control: None,
                runtime_profile: profile.clone(),
                session_id,
                pid_stamp: process_start_stamp(pid),
            },
        );

        self.record_synthetic_activity(
            app,
            &profile.id,
            ActivityOutcome::Info,
            ActivityKind::Session,
            "Restarted without sandbox (unprotected)".to_string(),
            None,
        );

        let app_clone = app.clone();
        let pid_key = profile.id.clone();
        std::thread::spawn(move || {
            let _ = child.wait();
            app_clone
                .state::<SessionManager>()
                .remove_session_if_id(&app_clone, &pid_key, session_id);
        });

        self.emit_sessions_and_refresh_trays(app, false);
        Ok(summary)
    }

    /// Update a running session's `runtime_profile` from a newly persisted profile
    /// while keeping launch-fixed fields (`telemetry`, `network.disabled`) that
    /// `sandbox-runtime`'s `updateConfig()` forbids changing after `initialize()`.
    fn sync_running_session_profile(
        &self,
        profile_id: &str,
        saved: &AppProfile,
    ) -> Option<AppProfile> {
        let mut sessions = self.sessions.lock().unwrap();
        let s = sessions.get_mut(profile_id)?;
        let launch_telemetry = s.runtime_profile.sandbox.telemetry.clone();
        let launch_net_disabled = s.runtime_profile.sandbox.network.disabled;
        let mut live = saved.clone();
        live.sandbox.telemetry = launch_telemetry;
        live.sandbox.network.disabled = launch_net_disabled;
        s.runtime_profile = live.clone();
        Some(live)
    }

    fn set_domain_rule(
        &self,
        app: &AppHandle,
        profile_id: &str,
        target: &str,
        allow: bool,
        permanent: bool,
    ) -> Result<(), String> {
        let seccomp = resolve_seccomp_path(app);
        if permanent {
            let store = ProfileStore::from_default_paths()?;
            let saved = store.update(profile_id, seccomp.as_deref(), |profile| {
                apply_domain_rule(&mut profile.sandbox.network, target, allow);
                profile.customized = true;
                Ok(())
            })?;
            if let Some(live) = self.sync_running_session_profile(profile_id, &saved) {
                if let Some(cfg_line) = serialize_runtime_control_config(&live, seccomp.as_deref()) {
                    self.send_control_line(profile_id, cfg_line);
                }
            }
            let _ = app.emit("sandbox-it://profile-updated", &saved);
        } else {
            let cfg_line = {
                let mut sessions = self.sessions.lock().unwrap();
                sessions.get_mut(profile_id).and_then(|s| {
                    apply_domain_rule(&mut s.runtime_profile.sandbox.network, target, allow);
                    serialize_runtime_control_config(&s.runtime_profile, seccomp.as_deref())
                })
            };
            if let Some(line) = cfg_line {
                self.send_control_line(profile_id, line);
            }
        }

        Ok(())
    }

    pub fn allow_blocked_domain(
        &self,
        app: &AppHandle,
        profile_id: &str,
        host_port: &str,
        permanent: bool,
    ) -> Result<(), String> {
        let target = host_port.trim().to_string();
        if target.is_empty() {
            return Err("Domain/host cannot be empty".to_string());
        }
        self.set_domain_rule(app, profile_id, &target, true, permanent)
    }

    pub fn deny_blocked_domain(
        &self,
        app: &AppHandle,
        profile_id: &str,
        host_port: &str,
        permanent: bool,
    ) -> Result<(), String> {
        let target = host_port.trim().to_string();
        if target.is_empty() {
            return Err("Domain/host cannot be empty".to_string());
        }
        self.set_domain_rule(app, profile_id, &target, false, permanent)
    }

    pub fn allow_blocked_path(
        &self,
        app: &AppHandle,
        profile_id: &str,
        path: &str,
        read: bool,
    ) -> Result<(), String> {
        let trimmed = checked_allow_path(path)?;
        let seccomp = resolve_seccomp_path(app);
        let store = ProfileStore::from_default_paths()?;
        let saved = store.update(profile_id, seccomp.as_deref(), |profile| {
            // A deny rule beats an allow at launch, so a grant under a covered deny
            // entry would silently do nothing: refuse and point at the Files tab.
            // Only the list this grant actually touches can cover it.
            let working_dir = expand_tilde_working_dir(
                profile.target.working_dir.as_deref(),
                dirs::home_dir().as_deref(),
            );
            let deny_list = deny_list_for(profile, read);
            if let Some(entry) = deny_covering(deny_list, &trimmed, working_dir.as_deref()) {
                return Err(format!(
                    "Path is covered by a deny-{} rule (\"{}\"); remove it in the Files & folders tab first.",
                    if read { "read" } else { "write" },
                    entry
                ));
            }
            if apply_path_allow_rule(profile, &trimmed, read) {
                profile.customized = true;
            }
            Ok(())
        })?;
        self.sync_running_session_profile(profile_id, &saved);
        // Filesystem enforcement is fixed at launch on both platforms, so no
        // live control swap: the persisted rule applies on next launch.
        let _ = app.emit("sandbox-it://profile-updated", &saved);
        Ok(())
    }
}

/// Add `target` to one domain list and remove it from the other, so the
/// allow and deny lists stay disjoint (user rule).
fn apply_domain_rule(network: &mut NetworkConfig, target: &str, allow: bool) {
    let (into, out_of) = if allow {
        (&mut network.allowed_domains, &mut network.denied_domains)
    } else {
        (&mut network.denied_domains, &mut network.allowed_domains)
    };
    if !into.iter().any(|d| d == target) {
        into.push(target.to_string());
    }
    out_of.retain(|d| d != target);
}

/// Validate an Allow target from telemetry: absolute (or ~/), wildcard-free,
/// no NUL, no parent-directory traversal (`..`). Trailing slashes are trimmed
/// (the runtime strips them too).
fn checked_allow_path(path: &str) -> Result<String, String> {
    let trimmed = path.trim().trim_end_matches('/');
    if trimmed.is_empty() || trimmed.contains('*') {
        return Err("Path cannot be empty or contain wildcards".to_string());
    }
    if trimmed.contains('\0') {
        return Err("Path cannot contain a NUL byte".to_string());
    }
    if Path::new(trimmed)
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err("Path cannot contain parent-directory traversal (..)".to_string());
    }
    if !(trimmed.starts_with('/') || (trimmed.starts_with("~/") && trimmed.len() > 2)) {
        return Err("Path must be absolute or start with ~/".to_string());
    }
    Ok(trimmed.to_string())
}

fn resolve_path_for_prefix(
    raw: &str,
    home: Option<&Path>,
    working_dir: Option<&Path>,
) -> Option<PathBuf> {
    if raw == "~" {
        home.map(Path::to_path_buf)
    } else if let Some(rest) = raw.strip_prefix("~/") {
        home.map(|h| h.join(rest))
    } else if raw.starts_with('/') {
        Some(PathBuf::from(raw))
    } else {
        working_dir.map(|w| w.join(raw))
    }
}

fn normalize_prefix_str(path: &Path) -> String {
    let s = path.to_string_lossy();
    if s == "/" {
        "/".to_string()
    } else {
        s.trim_end_matches('/').to_string()
    }
}

/// The first deny entry covering `path` exactly or as an ancestor dir. Relative
/// entries resolve against the profile working dir (matching the runtime's
/// normalizePathForSandbox); plain glob entries containing `*` are skipped.
/// shortcut: string-level match ignores symlinks; upgrade to canonicalized
/// comparison if symlinked deny dirs cause false negatives.
fn deny_covering(
    deny: &[FilesystemPathEntry],
    path: &str,
    working_dir: Option<&Path>,
) -> Option<String> {
    let home = dirs::home_dir();
    let target_path = resolve_path_for_prefix(path, home.as_deref(), working_dir)
        .unwrap_or_else(|| PathBuf::from(path));
    let target = normalize_prefix_str(&target_path);
    for entry in deny {
        let raw = entry_path(entry);
        if raw.is_empty() {
            continue;
        }
        if matches!(entry, FilesystemPathEntry::Plain(_)) && raw.contains('*') {
            continue;
        }
        let Some(base_path) = resolve_path_for_prefix(raw, home.as_deref(), working_dir) else {
            continue;
        };
        let base = normalize_prefix_str(&base_path);
        let covered = if base == "/" {
            target.starts_with('/')
        } else {
            target == base || target.starts_with(&format!("{base}/"))
        };
        if covered {
            return Some(raw.to_string());
        }
    }
    None
}

/// The deny list a grant can actually collide with: denyWrite does not
/// restrict reads, and denyRead does not restrict writes.
fn deny_list_for(profile: &AppProfile, read: bool) -> &[FilesystemPathEntry] {
    if read {
        &profile.sandbox.filesystem.deny_read
    } else {
        &profile.sandbox.filesystem.deny_write
    }
}

/// Record a user-approved blocked path. `read` grants read access only; write
/// grants also remember the path as the app's own data dir (protected, re-merged
/// on preset switch). Paths containing glob metacharacters (`?`, `[`, `]`, `{`,
/// `}`) are stored as literal entries so the runtime never expands them into
/// wider grants. Returns whether anything changed, so a duplicate grant does not
/// mark a clean profile customized.
fn apply_path_allow_rule(profile: &mut AppProfile, path: &str, read: bool) -> bool {
    if read {
        let allow_read = profile
            .sandbox
            .filesystem
            .allow_read
            .get_or_insert_with(Vec::new);
        if allow_read.iter().any(|e| entry_path(e) == path) {
            return false;
        }
        allow_read.push(literal_if_glob(path));
        return true;
    }
    let mut changed = false;
    if !profile
        .sandbox
        .filesystem
        .allow_write
        .iter()
        .any(|e| entry_path(e) == path)
    {
        profile.sandbox.filesystem.allow_write.push(literal_if_glob(path));
        changed = true;
    }
    if !profile.own_data_dirs.iter().any(|d| d == path) {
        profile.own_data_dirs.push(path.to_string());
        // Resolved copies must be absolute (the UI guard string-matches those).
        let resolved = expand_tilde_working_dir(Some(path), dirs::home_dir().as_deref())
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string());
        profile.own_data_dirs_resolved.push(resolved);
        changed = true;
    }
    changed
}

#[tauri::command]
pub async fn launch_app(app: AppHandle, id: String) -> Result<SessionSummary, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let profile = ProfileStore::from_default_paths()?.get(&id)?;
        app.state::<SessionManager>().launch_sandboxed(&app, profile)
    })
    .await
    .map_err(|e| format!("launch_app worker panicked: {e}"))?
}

#[tauri::command]
pub async fn stop_app(app: AppHandle, id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || app.state::<SessionManager>().stop_session(&app, &id))
        .await
        .map_err(|e| format!("stop_app worker panicked: {e}"))?
}

#[tauri::command]
pub async fn restart_with_preset(
    app: AppHandle,
    id: String,
    category: AppCategory,
    preset_id: String,
) -> Result<AppProfile, String> {
    let seccomp = resolve_seccomp_path(&app);
    tauri::async_runtime::spawn_blocking(move || {
        let manager = app.state::<SessionManager>();
        let was_running = manager
            .list_sessions()
            .iter()
            .any(|s| s.profile_id == id);
        if was_running {
            manager.stop_session(&app, &id)?;
        }
        let updated = ProfileStore::from_default_paths()?.apply_preset(
            &id,
            category,
            &preset_id,
            seccomp.as_deref(),
        )?;
        let _ = app.emit("sandbox-it://profile-updated", &updated);
        if was_running {
            manager.launch_sandboxed(&app, updated.clone())?;
        }
        Ok(updated)
    })
    .await
    .map_err(|e| format!("restart_with_preset worker panicked: {e}"))?
}

#[tauri::command]
pub async fn restart_with_custom_preset(
    app: AppHandle,
    id: String,
    preset_id: String,
) -> Result<AppProfile, String> {
    let seccomp = resolve_seccomp_path(&app);
    tauri::async_runtime::spawn_blocking(move || {
        let manager = app.state::<SessionManager>();
        let was_running = manager
            .list_sessions()
            .iter()
            .any(|s| s.profile_id == id);
        if was_running {
            manager.stop_session(&app, &id)?;
        }
        let presets = CustomPresetStore::from_default_paths()?;
        let preset = presets.get(&preset_id)?;
        let updated = ProfileStore::from_default_paths()?
            .apply_custom_preset(&id, &preset, seccomp.as_deref())?;
        let _ = app.emit("sandbox-it://profile-updated", &updated);
        if was_running {
            manager.launch_sandboxed(&app, updated.clone())?;
        }
        Ok(updated)
    })
    .await
    .map_err(|e| format!("restart_with_custom_preset worker panicked: {e}"))?
}

/// Relaunch the running app with its saved profile, picking up rules that are
/// fixed at exec (filesystem grants) without touching the preset.
#[tauri::command]
pub async fn restart_app(app: AppHandle, id: String) -> Result<SessionSummary, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let manager = app.state::<SessionManager>();
        if !manager.list_sessions().iter().any(|s| s.profile_id == id) {
            return Err("Application is not running".to_string());
        }
        manager.stop_session(&app, &id)?;
        let profile = ProfileStore::from_default_paths()?.get(&id)?;
        manager.launch_sandboxed(&app, profile)
    })
    .await
    .map_err(|e| format!("restart_app worker panicked: {e}"))?
}

#[tauri::command]
pub async fn restart_unprotected(app: AppHandle, id: String) -> Result<SessionSummary, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<SessionManager>().restart_unprotected(&app, &id)
    })
    .await
    .map_err(|e| format!("restart_unprotected worker panicked: {e}"))?
}

#[tauri::command]
pub fn list_sessions(app: AppHandle) -> Vec<SessionSummary> {
    app.state::<SessionManager>().list_sessions()
}

#[tauri::command]
pub fn list_activity(app: AppHandle, profile_id: String) -> Vec<ActivityEntry> {
    app.state::<SessionManager>().list_activity(&profile_id)
}

#[tauri::command]
pub fn clear_activity(app: AppHandle, profile_id: String) -> Result<(), String> {
    crate::profiles::schema::validate_profile_id(&profile_id)?;
    app.state::<SessionManager>().clear_activity(&profile_id);
    if let Ok(logs_dir) = crate::paths::logs_dir() {
        let p = logs_dir.join(format!("{profile_id}.jsonl"));
        let r = PathBuf::from(format!("{}.1", p.display()));
        let _ = std::fs::remove_file(p);
        let _ = std::fs::remove_file(r);
    }
    crate::tray::sync_app_trays(&app);
    Ok(())
}

#[tauri::command]
pub async fn allow_blocked_domain(
    app: AppHandle,
    profile_id: String,
    host_port: String,
    permanent: bool,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<SessionManager>().allow_blocked_domain(
            &app,
            &profile_id,
            &host_port,
            permanent,
        )
    })
    .await
    .map_err(|e| format!("allow_blocked_domain worker panicked: {e}"))?
}

#[tauri::command]
pub async fn allow_blocked_path(
    app: AppHandle,
    profile_id: String,
    path: String,
    read: bool,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<SessionManager>().allow_blocked_path(&app, &profile_id, &path, read)
    })
    .await
    .map_err(|e| format!("allow_blocked_path worker panicked: {e}"))?
}

#[tauri::command]
pub async fn deny_blocked_domain(
    app: AppHandle,
    profile_id: String,
    host_port: String,
    permanent: bool,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<SessionManager>()
            .deny_blocked_domain(&app, &profile_id, &host_port, permanent)
    })
    .await
    .map_err(|e| format!("deny_blocked_domain worker panicked: {e}"))?
}

/// An outside instance of the profile's executable, found at launch time.
#[derive(Debug, Clone, Serialize)]
pub struct LaunchConflict {
    pub pid: u32,
    pub name: String,
}

/// Resolve `target.command` to a real executable path: bare names go through
/// PATH, both forms get symlink resolution. `None` when not found — the launch
/// itself will report the real error.
fn resolve_target_exe(command: &str) -> Option<PathBuf> {
    let candidate = if command.contains('/') {
        PathBuf::from(command)
    } else {
        crate::paths::effective_path_dirs()
            .into_iter()
            .map(|dir| dir.join(command))
            .find(|p| p.is_file())?
    };
    std::fs::canonicalize(&candidate).ok()
}

/// PIDs that belong to sandbox-it and must never be treated as conflicts:
/// the app itself plus every running session's tree (sidecar, sandbox,
/// bridge socats).
fn owned_pids_from(parentage: &HashMap<u32, u32>, app: &AppHandle) -> HashSet<u32> {
    let children = crate::proc_tree::children_of(parentage);
    let mut owned = HashSet::new();
    owned.insert(std::process::id());
    for session in app.state::<SessionManager>().list_sessions() {
        owned.extend(crate::proc_tree::descendants(session.pid, &children));
    }
    owned
}

#[cfg(target_os = "linux")]
fn owned_pids(app: &AppHandle) -> HashSet<u32> {
    owned_pids_from(&crate::proc_tree::parentage("/proc"), app)
}

#[cfg(target_os = "macos")]
fn owned_pids(app: &AppHandle) -> HashSet<u32> {
    let parentage: HashMap<u32, u32> = crate::proc_tree::ps_process_table()
        .into_iter()
        .map(|(pid, ppid, _)| (pid, ppid))
        .collect();
    owned_pids_from(&parentage, app)
}

/// The session's whole process tree (sidecar + wrapper + app + backends), used
/// by stop_session so declared backends don't outlive the app.
#[cfg(target_os = "linux")]
fn session_tree(root: u32) -> HashSet<u32> {
    let children = crate::proc_tree::children_of(&crate::proc_tree::parentage("/proc"));
    let mut tree = crate::proc_tree::descendants(root, &children);
    tree.insert(root);
    tree
}

#[cfg(target_os = "macos")]
fn session_tree(root: u32) -> HashSet<u32> {
    let parentage: HashMap<u32, u32> = crate::proc_tree::ps_process_table()
        .into_iter()
        .map(|(pid, ppid, _)| (pid, ppid))
        .collect();
    let children = crate::proc_tree::children_of(&parentage);
    let mut tree = crate::proc_tree::descendants(root, &children);
    tree.insert(root);
    tree
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn session_tree(root: u32) -> HashSet<u32> {
    HashSet::from([root])
}

/// Processes whose executable is the profile's target, excluding everything
/// sandbox-it owns. On macOS there is no /proc: `ps` gives pid + executable,
/// matched by full path, with a basename fallback only when `ps` reported a
/// bare name (no slash) — a full path from another directory never matches
/// by basename alone.
#[cfg(target_os = "linux")]
fn find_external_instances(proc_root: &str, exe: &Path, exclude: &HashSet<u32>) -> Vec<LaunchConflict> {
    let name = exe
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut conflicts = Vec::new();
    let Ok(entries) = std::fs::read_dir(proc_root) else {
        return conflicts;
    };
    for entry in entries.flatten() {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        if exclude.contains(&pid) {
            continue;
        }
        let Ok(link) = std::fs::read_link(entry.path().join("exe")) else {
            continue;
        };
        if link == exe {
            conflicts.push(LaunchConflict { pid, name: name.clone() });
        }
    }
    conflicts.sort_by_key(|c| c.pid);
    conflicts
}

#[cfg(target_os = "macos")]
fn find_external_instances_in_table(
    table: &[(u32, u32, String)],
    exe: &Path,
    exclude: &HashSet<u32>,
) -> Vec<LaunchConflict> {
    let name = exe
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut conflicts = Vec::new();
    for (pid, _ppid, comm) in table {
        if exclude.contains(pid) {
            continue;
        }
        let comm_path = Path::new(comm);
        // Basename fallback only when `ps` reported a bare name (no slash):
        // a full path from another directory must not match by basename alone.
        if comm_path == exe
            || (!comm.contains('/') && comm_path.file_name().is_some_and(|n| n == name.as_str()))
        {
            conflicts.push(LaunchConflict {
                pid: *pid,
                name: name.clone(),
            });
        }
    }
    conflicts.sort_by_key(|c| c.pid);
    conflicts
}

#[cfg(target_os = "macos")]
fn find_external_instances(_proc_root: &str, exe: &Path, exclude: &HashSet<u32>) -> Vec<LaunchConflict> {
    let table = crate::proc_tree::ps_process_table();
    find_external_instances_in_table(&table, exe, exclude)
}

fn stop_external_instances(app: &AppHandle, id: &str) -> Result<(), String> {
    let profile = ProfileStore::from_default_paths()?.get(id)?;
    let Some(exe) = resolve_target_exe(&profile.target.command) else {
        return Ok(());
    };
    let conflicts = find_external_instances("/proc", &exe, &owned_pids(app));
    for conflict in &conflicts {
        if unsafe { libc::kill(conflict.pid as i32, libc::SIGTERM) } != 0 {
            if std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH) {
                continue;
            }
            return Err(format!("could not signal pid {} ({})", conflict.pid, conflict.name));
        }
    }
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        let alive = conflicts.iter().any(|c| unsafe { libc::kill(c.pid as i32, 0) } == 0);
        if !alive {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    Err(format!(
        "{} did not stop within 3s — close it manually and retry",
        conflicts
            .iter()
            .map(|c| c.pid.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    ))
}

/// Conflict scan for the headless `--run` path: no AppHandle, so the session
/// manager can't be consulted — sandboxed copies are recognised by a
/// sandbox-it/srt-sidecar/bwrap ancestor instead. A daemonised backend that
/// reparents to init (ppid 1) loses that ancestry, so ppid-1 matches are
/// suppressed while a sandbox process is running.
pub fn headless_launch_conflicts(profile_id: &str) -> Result<Vec<LaunchConflict>, String> {
    let profile = ProfileStore::from_default_paths()?.get(profile_id)?;
    let Some(exe) = resolve_target_exe(&profile.target.command) else {
        return Ok(Vec::new());
    };
    let exclude = HashSet::from([std::process::id()]);
    #[cfg(target_os = "macos")]
    {
        let table = crate::proc_tree::ps_process_table();
        let parents: HashMap<u32, (u32, String)> = table
            .iter()
            .map(|(p, pp, comm)| (*p, (*pp, comm.clone())))
            .collect();
        let mut conflicts = find_external_instances_in_table(&table, &exe, &exclude);
        conflicts.retain(|c| !has_sandboxed_ancestor_in_macos(&parents, c.pid));
        Ok(conflicts)
    }
    #[cfg(target_os = "linux")]
    {
        let name = exe
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut entries = Vec::new();
        if let Ok(read_entries) = std::fs::read_dir("/proc") {
            for entry in read_entries.flatten() {
                let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
                    continue;
                };
                let comm = crate::proc_tree::comm_of("/proc", pid);
                let cmdline = if is_sandboxed_comm(&comm) {
                    std::fs::read(entry.path().join("cmdline")).unwrap_or_default()
                } else {
                    Vec::new()
                };
                let ppid = std::fs::read_to_string(entry.path().join("stat"))
                    .ok()
                    .and_then(|stat| {
                        let close = stat.rfind(')')?;
                        stat[close + 1..]
                            .split_whitespace()
                            .nth(1)
                            .and_then(|v| v.parse::<u32>().ok())
                    });
                let exe_matches = !exclude.contains(&pid)
                    && std::fs::read_link(entry.path().join("exe"))
                        .map(|link| link == exe)
                        .unwrap_or(false);
                entries.push(LinuxProcEntry {
                    pid,
                    ppid,
                    comm,
                    cmdline,
                    exe_matches,
                });
            }
        }
        Ok(collect_linux_headless_conflicts(&entries, profile_id, &name, &exclude))
    }
}

#[cfg(target_os = "linux")]
#[derive(Clone)]
struct LinuxProcEntry {
    pid: u32,
    ppid: Option<u32>,
    comm: String,
    cmdline: Vec<u8>,
    exe_matches: bool,
}

#[cfg(target_os = "linux")]
fn cmdline_matches_profile(raw: &[u8], profile_id: &str) -> bool {
    let settings_suffix = format!("/{profile_id}.sandbox.json");
    let args: Vec<String> = raw
        .split(|&b| b == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect();
    args.iter().any(|arg| arg.ends_with(&settings_suffix))
        || args.windows(2).any(|w| w[0] == "--run" && w[1] == profile_id)
}

#[cfg(target_os = "linux")]
fn has_sandboxed_ancestor_in_map(
    parentage: &HashMap<u32, u32>,
    comms: &HashMap<u32, String>,
    pid: u32,
) -> bool {
    let mut cur = pid;
    for _ in 0..32 {
        let Some(ppid) = parentage.get(&cur).copied() else {
            return false;
        };
        if ppid == 0 {
            return false;
        }
        if comms
            .get(&ppid)
            .is_some_and(|comm| is_sandboxed_comm(comm))
        {
            return true;
        }
        cur = ppid;
    }
    false
}

#[cfg(target_os = "linux")]
fn collect_linux_headless_conflicts(
    entries: &[LinuxProcEntry],
    profile_id: &str,
    target_name: &str,
    exclude: &HashSet<u32>,
) -> Vec<LaunchConflict> {
    let mut parentage = HashMap::new();
    let mut comms = HashMap::new();
    let mut profile_sandbox_running = false;
    let mut conflicts = Vec::new();

    for e in entries {
        comms.insert(e.pid, e.comm.clone());
        if let Some(ppid) = e.ppid {
            parentage.insert(e.pid, ppid);
        }
        if !exclude.contains(&e.pid)
            && is_sandboxed_comm(&e.comm)
            && cmdline_matches_profile(&e.cmdline, profile_id)
        {
            profile_sandbox_running = true;
        }
        if !exclude.contains(&e.pid) && e.exe_matches {
            conflicts.push(LaunchConflict {
                pid: e.pid,
                name: target_name.to_string(),
            });
        }
    }

    conflicts.retain(|c| !has_sandboxed_ancestor_in_map(&parentage, &comms, c.pid));
    // A daemonised backend reparents to init (ppid 1) or systemd --user
    // and loses its sandboxed ancestry; when another sandbox process for this
    // profile is running, suppress those reparented matches.
    if profile_sandbox_running {
        conflicts.retain(|c| match parentage.get(&c.pid).copied() {
            Some(1) => false,
            Some(ppid) => comms.get(&ppid).map(String::as_str) != Some("systemd"),
            None => true,
        });
    }
    conflicts.sort_by_key(|c| c.pid);
    conflicts
}

fn is_sandboxed_comm(comm: &str) -> bool {
    let base = Path::new(comm)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(comm)
        .to_lowercase();
    base == "sandbox-it" || base == "bwrap" || base == "sandbox-exec" || base.starts_with("srt-sidecar")
}

#[cfg(target_os = "macos")]
fn has_sandboxed_ancestor_in_macos(parents: &HashMap<u32, (u32, String)>, pid: u32) -> bool {
    let mut cur = pid;
    for _ in 0..32 {
        let Some((ppid, comm)) = parents.get(&cur) else {
            return false;
        };
        if is_sandboxed_comm(comm) {
            return true;
        }
        if *ppid == cur {
            return false;
        }
        cur = *ppid;
    }
    false
}

#[tauri::command]
pub async fn check_launch_conflicts(app: AppHandle, id: String) -> Result<Vec<LaunchConflict>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let profile = ProfileStore::from_default_paths()?.get(&id)?;
        let Some(exe) = resolve_target_exe(&profile.target.command) else {
            return Ok(Vec::new());
        };
        Ok(find_external_instances("/proc", &exe, &owned_pids(&app)))
    })
    .await
    .map_err(|e| format!("check_launch_conflicts worker panicked: {e}"))?
}

#[tauri::command]
pub async fn stop_launch_conflicts(app: AppHandle, id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || stop_external_instances(&app, &id))
        .await
        .map_err(|e| format!("stop_launch_conflicts worker panicked: {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::schema::{
        AppCategory, AppTarget, AppType, BackendDecl, FilesystemConfig, LauncherState,
        NetworkConfig, SandboxRuntimeConfig,
    };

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
        let mut profile = dummy_profile(None);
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
            script.contains("'backend' 'it'\\''s' >>\"$log\" 2>&1 &\npids+=($!)"),
            "{script}"
        );
        assert!(script.contains("trap cleanup EXIT TERM INT"), "{script}");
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
        let mut profile = dummy_profile(None);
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
        let mut profile = dummy_profile(None);
        profile.backends = vec![BackendDecl {
            name: "relay".to_string(),
            command: vec!["browse".to_string(), "serve".to_string()],
        }];
        let wrapper = prepare_backend_wrapper(&profile, &dir).unwrap();
        assert_eq!(wrapper.script_path, dir.join("opencode.contain.sh"));
        let script = std::fs::read_to_string(&wrapper.script_path).unwrap();
        assert!(script.contains("'browse' 'serve' >>\"$log\""), "{script}");
        assert!(script.contains("pids+=($!)"), "{script}");
        assert!(script.contains("wait \"$fg\""), "{script}");
        // Startup-failure sentinel: checked ~1 s after launch, name reported.
        assert!(script.contains("backend_failcheck \"$!\" 'relay' &"), "{script}");
        // The failcheck's group is tracked so cleanup kills it: an untracked
        // failcheck that wakes after the wrapper exits would write into the
        // next session's sentinel (false report).
        assert!(script.contains("failpids+=($!)"), "{script}");
        assert!(script.contains("kill -0 \"$1\""), "{script}");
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
    #[cfg(unix)]
    fn backend_failcheck_reports_dead_backend() {
        // End-to-end: a backend that dies instantly is reported by name into
        // the sentinel while the (sleeping) frontend keeps the wrapper alive.
        // The wrapper resolves the log dir from the process env (same as the
        // runtime), so point CLAUDE_CODE_TMPDIR at the test dir.
        let dir = std::env::temp_dir().join("backend-failcheck-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::env::set_var("CLAUDE_CODE_TMPDIR", dir.to_string_lossy().to_string());
        let mut profile = dummy_profile(None);
        profile.backends = vec![BackendDecl {
            name: "relay".to_string(),
            command: vec!["false".to_string()],
        }];
        profile.target.command = "sleep".to_string();
        profile.target.args = vec!["3".to_string()];
        let script = render_contain_script(&profile);
        let script_path = dir.join("contain.sh");
        write_wrapper_script(&script_path, &script).unwrap();
        let mut child = std::process::Command::new("bash")
            .arg(&script_path)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        // Resolve the sentinel path while the env var is still set (the script
        // embeds absolute paths, so the child does not need the env anymore).
        let sentinel = backend_failfile_path("opencode");
        std::env::remove_var("CLAUDE_CODE_TMPDIR");
        // The failcheck fires ~1 s in; give it margin, then read the sentinel.
        std::thread::sleep(Duration::from_millis(2000));
        let content = std::fs::read_to_string(&sentinel).unwrap_or_default();
        assert!(content.contains("relay"), "{content}");
        let _ = child.kill();
        let _ = child.wait();
        let _ = std::fs::remove_dir_all(&dir);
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
        let mut profile = dummy_profile(None);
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

    #[cfg(target_os = "linux")]
    #[test]
    fn finds_matching_exe_and_respects_exclusions() {
        // Fake /proc: pid 100 runs the target exe, 200 runs something else,
        // 300 runs the target exe but is owned (excluded).
        let dir = std::env::temp_dir().join("conflict-scan-test");
        let _ = std::fs::remove_dir_all(&dir);
        let raw = dir.join("target-bin");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&raw, b"").unwrap();
        let exe = std::fs::canonicalize(&raw).unwrap();
        for pid in [100, 200, 300] {
            std::fs::create_dir_all(dir.join(pid.to_string())).unwrap();
            let target = if pid == 200 { "/bin/sh" } else { exe.to_str().unwrap() };
            std::os::unix::fs::symlink(target, dir.join(pid.to_string()).join("exe")).unwrap();
        }
        let hits = find_external_instances(dir.to_str().unwrap(), &exe, &HashSet::from([300]));
        assert_eq!(hits.len(), 1, "{hits:?}");
        assert_eq!(hits[0].pid, 100);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_read_blocked_grant_writes_allow_read() {
        let mut profile = dummy_profile(None);
        apply_path_allow_rule(&mut profile, "/home/u/Secret", true);
        apply_path_allow_rule(&mut profile, "/home/u/Secret", true);

        assert!(profile
            .sandbox
            .filesystem
            .allow_read
            .as_deref()
            .is_some_and(|list| list.iter().any(|e| entry_path(e) == "/home/u/Secret")));
        assert!(profile
            .sandbox
            .filesystem
            .allow_write
            .iter()
            .all(|e| entry_path(e) != "/home/u/Secret"));
        // ownDataDirs re-merge into allowWrite on every preset apply, so a read
        // grant must never join them.
        assert!(profile.own_data_dirs.is_empty());
        // A repeat grant changes nothing, so it must not mark the profile customized.
        assert!(!apply_path_allow_rule(&mut profile, "/home/u/Secret", true));

        let mut write_profile = dummy_profile(None);
        apply_path_allow_rule(&mut write_profile, "/home/u/Secret", false);
        assert!(write_profile
            .sandbox
            .filesystem
            .allow_write
            .iter()
            .any(|e| entry_path(e) == "/home/u/Secret"));
    }

    #[test]
    fn test_apply_path_allow_rule_records_identity() {
        let mut profile = dummy_profile(None);
        apply_path_allow_rule(&mut profile, "/home/u/.config/App", false);
        apply_path_allow_rule(&mut profile, "/home/u/.config/App", false);
        assert!(profile
            .sandbox
            .filesystem
            .allow_write
            .iter()
            .any(|e| crate::profiles::schema::entry_path(e) == "/home/u/.config/App"));
        assert_eq!(profile.own_data_dirs, vec!["/home/u/.config/App".to_string()]);
        assert_eq!(
            profile.own_data_dirs_resolved,
            vec!["/home/u/.config/App".to_string()]
        );
    }

    #[test]
    fn test_checked_allow_path_rejects_relative_and_trims_slash() {
        assert!(checked_allow_path("").is_err());
        assert!(checked_allow_path("foo.txt").is_err());
        assert!(checked_allow_path("~/x*").is_err());
        assert!(checked_allow_path("/tmp\0x").is_err());
        assert!(checked_allow_path("/tmp/../home/u/.ssh").is_err());
        assert!(checked_allow_path("~/../etc/passwd").is_err());
        assert!(checked_allow_path("~").is_err());
        assert!(checked_allow_path("~/").is_err());
        assert!(checked_allow_path("/").is_err());
        assert_eq!(checked_allow_path("/tmp/x/").unwrap(), "/tmp/x");
        assert_eq!(checked_allow_path("/tmp/foo..bar").unwrap(), "/tmp/foo..bar");
        assert_eq!(checked_allow_path("/tmp/dir[1]").unwrap(), "/tmp/dir[1]");
        assert_eq!(
            checked_allow_path("~/Library/Application Support/App").unwrap(),
            "~/Library/Application Support/App"
        );
    }

    #[test]
    fn test_deny_list_for_picks_the_list_the_grant_touches() {
        let mut profile = dummy_profile(None);
        profile.sandbox.filesystem.deny_write = vec!["~/.ssh".into()];
        profile.sandbox.filesystem.deny_read = vec!["~/.aws".into()];
        // denyWrite does not restrict reads: a read grant under it is valid.
        assert!(deny_covering(deny_list_for(&profile, true), "~/.ssh/id_rsa", None).is_none());
        // denyRead does not restrict writes, and vice versa.
        assert!(deny_covering(deny_list_for(&profile, false), "~/.aws/creds", None).is_none());
        // The list the grant touches still blocks it.
        assert!(deny_covering(deny_list_for(&profile, true), "~/.aws/creds", None).is_some());
        assert!(deny_covering(deny_list_for(&profile, false), "~/.ssh/id_rsa", None).is_some());
    }

    #[test]
    fn test_deny_covering_matches_baseline_and_working_dir_entries() {
        let home = dirs::home_dir().expect("home");
        let deny = vec![
            ".env".to_string().into(),
            "~/.ssh".to_string().into(),
            "~/.config/*".to_string().into(),
        ];
        // Relative .env before ~/.ssh with working_dir: None must NOT short-circuit.
        assert_eq!(
            deny_covering(&deny, &format!("{}/.ssh/id_rsa", home.to_string_lossy()), None)
                .as_deref(),
            Some("~/.ssh")
        );
        // ~/ target must match ~/.ssh deny rule.
        assert_eq!(
            deny_covering(&deny, "~/.ssh/id_rsa", None).as_deref(),
            Some("~/.ssh")
        );
        assert_eq!(deny_covering(&deny, "/tmp/other", None), None);
        assert_eq!(
            deny_covering(&deny, "/home/u/proj/.env", Some(Path::new("/home/u/proj"))).as_deref(),
            Some(".env")
        );
        // Exact "~" deny covers both ~/foo and $HOME/foo.
        let home_deny: Vec<FilesystemPathEntry> = vec!["~".to_string().into()];
        assert_eq!(deny_covering(&home_deny, "~/foo", None).as_deref(), Some("~"));
        assert_eq!(
            deny_covering(&home_deny, &format!("{}/foo", home.to_string_lossy()), None).as_deref(),
            Some("~")
        );
        // Root "/" deny covers absolute paths.
        let root_deny: Vec<FilesystemPathEntry> = vec!["/".to_string().into()];
        assert_eq!(deny_covering(&root_deny, "/tmp/x", None).as_deref(), Some("/"));
    }

    #[test]
    fn test_apply_path_allow_rule_uses_literal_for_glob_metachars() {
        let mut profile = dummy_profile(None);
        apply_path_allow_rule(&mut profile, "/tmp/dir[1]", false);
        assert!(matches!(
            profile.sandbox.filesystem.allow_write.last(),
            Some(FilesystemPathEntry::Literal { path, literal: true }) if path == "/tmp/dir[1]"
        ));
    }

    #[test]
    fn test_sync_running_session_profile_preserves_launch_fixed_fields() {
        let manager = SessionManager::default();
        let mut launch_profile = dummy_profile(None);
        launch_profile.id = "firefox".to_string();
        launch_profile.sandbox.telemetry = None;
        launch_profile.sandbox.network.disabled = None;

        manager.sessions.lock().unwrap().insert(
            "firefox".to_string(),
            ActiveSession {
                summary: session_summary(&launch_profile, 1234),
                control: None,
                runtime_profile: launch_profile,
                session_id: 1,
                pid_stamp: None,
            },
        );

        let mut saved = dummy_profile(Some(true));
        saved.id = "firefox".to_string();
        saved.sandbox.telemetry = Some(crate::profiles::schema::TelemetryConfig {
            filesystem: Some(false),
        });
        saved
            .sandbox
            .network
            .allowed_domains
            .push("api.example.com:443".to_string());

        let live = manager
            .sync_running_session_profile("firefox", &saved)
            .expect("active session");
        assert_eq!(live.sandbox.telemetry, None);
        assert_eq!(live.sandbox.network.disabled, None);
        assert!(live
            .sandbox
            .network
            .allowed_domains
            .contains(&"api.example.com:443".to_string()));

        let json = serialize_runtime_control_config(&live, None).expect("serializes");
        assert!(
            !json.contains("\"telemetry\""),
            "live update_config must not flip launch-fixed telemetry: {json}"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn test_collect_linux_headless_conflicts_ignores_self_and_other_profiles() {
        let proc_entry = |pid, ppid, comm: &str, cmdline: &[u8], exe_matches| LinuxProcEntry {
            pid,
            ppid,
            comm: comm.to_string(),
            cmdline: cmdline.to_vec(),
            exe_matches,
        };
        let systemd_pid = 100;
        let self_pid = 200;
        let ext_systemd = 300;
        let ext_shell = 301;
        let ext_init = 302;
        let bwrap_pid = 400;
        let child_in_sandbox = 401;
        let exclude = HashSet::from([self_pid]);

        let base = vec![
            proc_entry(systemd_pid, Some(1), "systemd", b"", false),
            proc_entry(self_pid, Some(systemd_pid), "sandbox-it", b"sandbox-it\0--run\0firefox\0", false),
            proc_entry(ext_systemd, Some(systemd_pid), "firefox", b"", true),
            proc_entry(ext_shell, Some(999), "firefox", b"", true),
            proc_entry(ext_init, Some(1), "firefox", b"", true),
            proc_entry(bwrap_pid, Some(1), "bwrap", b"", false),
            proc_entry(child_in_sandbox, Some(bwrap_pid), "firefox", b"", true),
        ];

        // Self PID must not suppress systemd/init-parented external copies.
        let pids: Vec<u32> = collect_linux_headless_conflicts(&base, "firefox", "firefox", &exclude)
            .into_iter()
            .map(|c| c.pid)
            .collect();
        assert_eq!(pids, vec![ext_systemd, ext_shell, ext_init]);

        // Other profile's sandbox and prefix-similar "--run firefox2" must not suppress firefox.
        let mut with_other = base.clone();
        with_other.push(proc_entry(
            500,
            Some(1),
            "srt-sidecar",
            b"srt-sidecar\0--settings\0/r/chrome.sandbox.json\0",
            false,
        ));
        with_other.push(proc_entry(
            501,
            Some(1),
            "sandbox-it",
            b"sandbox-it\0--run\0firefox2\0",
            false,
        ));
        let pids: Vec<u32> =
            collect_linux_headless_conflicts(&with_other, "firefox", "firefox", &exclude)
                .into_iter()
                .map(|c| c.pid)
                .collect();
        assert_eq!(pids, vec![ext_systemd, ext_shell, ext_init]);

        // Another running sandbox for this exact profile suppresses ppid==1 / systemd daemons
        // while still reporting normal shell-parented external instances.
        let mut with_same = base;
        with_same.push(proc_entry(
            600,
            Some(1),
            "srt-sidecar",
            b"srt-sidecar\0--settings\0/r/firefox.sandbox.json\0",
            false,
        ));
        let pids: Vec<u32> =
            collect_linux_headless_conflicts(&with_same, "firefox", "firefox", &exclude)
                .into_iter()
                .map(|c| c.pid)
                .collect();
        assert_eq!(pids, vec![ext_shell]);
    }

    #[test]
    fn test_apply_path_allow_rule_expands_tilde_in_resolved() {
        let mut profile = dummy_profile(None);
        apply_path_allow_rule(&mut profile, "~/dotdir", false);
        let home = dirs::home_dir().expect("home dir");
        assert_eq!(profile.own_data_dirs, vec!["~/dotdir".to_string()]);
        assert_eq!(
            profile.own_data_dirs_resolved,
            vec![home.join("dotdir").to_string_lossy().into_owned()]
        );
    }

    fn dummy_profile(network_disabled: Option<bool>) -> AppProfile {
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
                    disabled: network_disabled,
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
    fn test_apply_domain_rule_is_exclusive_and_dedupes() {
        let mut net = NetworkConfig {
            allowed_domains: vec!["evil.com".to_string()],
            denied_domains: vec!["evil.com".to_string()],
            ..Default::default()
        };
        apply_domain_rule(&mut net, "evil.com", true);
        assert_eq!(net.allowed_domains, vec!["evil.com"]);
        assert!(net.denied_domains.is_empty());
        apply_domain_rule(&mut net, "evil.com", true);
        assert_eq!(net.allowed_domains.len(), 1);
        apply_domain_rule(&mut net, "evil.com", false);
        assert_eq!(net.denied_domains, vec!["evil.com"]);
        assert!(net.allowed_domains.is_empty());
        apply_domain_rule(&mut net, "evil.com:80", true);
        assert_eq!(net.allowed_domains, vec!["evil.com:80"]);
        // Verbatim: host:port is a distinct rule from the bare domain.
        apply_domain_rule(&mut net, "evil.com", true);
        assert_eq!(
            net.allowed_domains,
            vec!["evil.com:80".to_string(), "evil.com".to_string()]
        );
    }

    #[test]
    fn test_expand_tilde_working_dir() {
        let home = Path::new("/home/alice");
        assert_eq!(
            expand_tilde_working_dir(Some("~"), Some(home)),
            Some(PathBuf::from("/home/alice"))
        );
        assert_eq!(
            expand_tilde_working_dir(Some("~/Projects/foo"), Some(home)),
            Some(PathBuf::from("/home/alice/Projects/foo"))
        );
        assert_eq!(
            expand_tilde_working_dir(Some("/tmp"), Some(home)),
            Some(PathBuf::from("/tmp"))
        );
        assert_eq!(expand_tilde_working_dir(Some("   "), Some(home)), None);
    }

    #[test]
    fn test_build_sidecar_args_never_passes_ask_network() {
        let cfg = Path::new("/cfg/opencode.sandbox.json");

        let args = build_sidecar_args(cfg, &dummy_profile(None), Some(3), Some(4));
        assert!(!args.contains(&"--ask-network".to_string()));
        assert!(!args.contains(&"--ask-timeout-ms".to_string()));
        assert!(args.windows(2).any(|w| w == ["--events-fd", "3"]));
        assert!(args.ends_with(&[
            "--".to_string(),
            "/usr/bin/opencode".to_string(),
            "--model".to_string(),
            "gpt".to_string()
        ]));

        let standalone = build_sidecar_args(cfg, &dummy_profile(None), None, None);
        assert!(!standalone.contains(&"--events-fd".to_string()));
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn test_build_sidecar_args_appends_no_sandbox_for_browser() {
        let cfg = Path::new("/cfg/opencode.sandbox.json");

        let mut browser = dummy_profile(None);
        browser.app_type = AppType::Gui;
        browser.category = AppCategory::WebBrowser;
        browser.sandbox.allow_browser_process = Some(true);
        let args = build_sidecar_args(cfg, &browser, None, None);
        assert!(args.ends_with(&["--no-sandbox".to_string(), "--test-type".to_string()]));

        let mut plain = dummy_profile(None);
        plain.app_type = AppType::Gui;
        plain.category = AppCategory::WebBrowser;
        plain.sandbox.allow_browser_process = None;
        let args_plain = build_sidecar_args(cfg, &plain, None, None);
        assert!(!args_plain.contains(&"--no-sandbox".to_string()));
    }

    #[cfg(unix)]
    #[test]
    fn test_sidecar_pipe_preexec_keeps_events_and_control_channels_alive() {
        let (events_r, events_w) = create_pipe_pair().unwrap();
        let (control_r, control_w) = create_pipe_pair().unwrap();

        let mut cmd = Command::new("sh");
        cmd.arg("-c")
            .arg("printf 'ping\\n' >&3; read -r line <&4; printf 'got:%s\\n' \"$line\" >&3");
        unsafe {
            cmd.pre_exec(sidecar_pipe_preexec(
                events_w, control_r, events_r, control_w, true,
            ));
        }

        let mut child = cmd.spawn().expect("spawn sh");
        // Mirror the real launch path: drop the parent's copies of the child ends
        // so the events pipe EOFs when the child exits.
        unsafe {
            libc::close(events_w);
            libc::close(control_r);
        }
        {
            let mut ctrl = unsafe { File::from_raw_fd(control_w) };
            writeln!(ctrl, "pong").expect("write control line");
        }
        let mut ev = BufReader::new(unsafe { File::from_raw_fd(events_r) });
        let mut lines = Vec::new();
        loop {
            let mut line = String::new();
            if ev.read_line(&mut line).unwrap_or(0) == 0 {
                break;
            }
            lines.push(line);
        }
        let _ = child.wait();
        assert_eq!(lines, vec!["ping\n".to_string(), "got:pong\n".to_string()]);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn test_macos_chromium_proxy_hint_uses_dynamic_http_proxy() {
        let (cmd, args) = apply_chromium_proxy_hint(
            "/Applications/Chromium.app/Contents/MacOS/Chromium",
            &["--new-window".to_string()],
            true,
            true,
        );
        assert_eq!(cmd, "/bin/sh");
        assert_eq!(args[0], "-c");
        assert!(args[1].contains("HTTP_PROXY"));
        assert!(args[1].contains("--proxy-server=http://"));
        assert_eq!(args[2], "/Applications/Chromium.app/Contents/MacOS/Chromium");
        assert_eq!(args[3], "--new-window");

        // Disabled network or existing --proxy-server leaves command untouched
        let (cmd2, args2) = apply_chromium_proxy_hint(
            "/Applications/Chromium.app/Contents/MacOS/Chromium",
            &[],
            true,
            false,
        );
        assert_eq!(cmd2, "/Applications/Chromium.app/Contents/MacOS/Chromium");
        assert!(args2.is_empty());

        // Verify unbound-HTTP_PROXY safety when HTTP_PROXY is unset.
        let exec_lines = macos_proxy_wait_lines("'/bin/echo' '--flag'");
        let out = Command::new("/bin/bash")
            .args(["-u", "-c", &exec_lines])
            .env_remove("HTTP_PROXY")
            .output()
            .expect("bash -u should run");
        assert!(
            out.status.success(),
            "stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "--flag");
    }

    #[test]
    fn test_is_sandboxed_comm_matches_full_paths_and_sandbox_exec() {
        assert!(is_sandboxed_comm("/usr/bin/sandbox-exec"));
        assert!(is_sandboxed_comm("/Applications/Sandbox-It.app/Contents/MacOS/sandbox-it"));
        assert!(is_sandboxed_comm("/path/to/srt-sidecar-universal-apple-darwin"));
        assert!(is_sandboxed_comm("bwrap"));
        assert!(!is_sandboxed_comm("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"));
    }

    #[test]
    fn test_serialize_runtime_control_config_preserves_chromium_proxy_flag() {
        let mut profile = dummy_profile(None);
        profile.target.chromium_proxy_hint = true;
        assert_eq!(profile.sandbox.network.allow_unauthenticated_http_proxy, None);

        let raw = serialize_runtime_control_config(&profile, None).expect("config serializes");
        let parsed: serde_json::Value = serde_json::from_str(&raw).expect("valid json");
        assert_eq!(parsed["network"]["allowUnauthenticatedHttpProxy"], true);
    }

    #[test]
    fn test_format_host_port_brackets_bare_ipv6() {
        assert_eq!(format_host_port("fe80::1", 8080), "[fe80::1]:8080");
        assert_eq!(format_host_port("127.0.0.1", 3128), "127.0.0.1:3128");
        assert_eq!(format_host_port("[fe80::1]", 80), "[fe80::1]:80");
    }

    #[test]
    fn test_prepare_app_data_env_branches_on_app_type() {
        let id = format!("unit-appdata-{}", std::process::id());
        let base = crate::paths::app_data_dir(&id).unwrap();
        // macOS: Cli/Tui get XDG dirs, Gui does not. Linux: every type does.
        let xdg_type = if cfg!(target_os = "macos") {
            AppType::Cli
        } else {
            AppType::Gui
        };
        let mut cmd = std::process::Command::new("/bin/true");
        prepare_app_data_env(&id, xdg_type, false, &mut cmd);
        let data_home = base.join("data");
        assert!(
            cmd
                .get_envs()
                .any(|(k, v)| k == "XDG_DATA_HOME" && v == Some(data_home.as_os_str())),
            "XDG_DATA_HOME not set for an XDG app-data type"
        );
        assert!(data_home.exists(), "XDG data dir was not created");
        // use_host_app_data opts out of the redirect entirely.
        let mut cmd3 = std::process::Command::new("/bin/true");
        prepare_app_data_env(&id, xdg_type, true, &mut cmd3);
        assert!(
            !cmd3.get_envs().any(|(k, _)| k.to_str().is_some_and(|s| s.starts_with("XDG_"))),
            "use_host_app_data must not set XDG vars"
        );
        // On macOS, Gui does not use XDG app data: no XDG vars are set at all.
        if cfg!(target_os = "macos") {
            let mut cmd2 = std::process::Command::new("/bin/true");
            prepare_app_data_env(&id, AppType::Gui, false, &mut cmd2);
            assert!(
                !cmd2.get_envs().any(|(k, _)| k.to_str().is_some_and(|s| s.starts_with("XDG_"))),
                "Gui must not get XDG vars on macOS"
            );
        }
        let _ = std::fs::remove_dir_all(&base);
    }
}
