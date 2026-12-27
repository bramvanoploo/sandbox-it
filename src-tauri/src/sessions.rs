use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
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
pub use crate::backends::{
    prepare_backend_wrapper, render_contain_script, write_wrapper_script, BackendWrapperLaunch,
};
use crate::backends::{prepare_backend_failfile, read_backend_failures, sanitized_backend_names};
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
    Restart,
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
    /// True when the connected `--run` bridge client advertises `canRestart`.
    pub bridge_can_restart: bool,
    /// Set right before intentional Stop/Restart signaling so the backend
    /// failure watcher exits instead of recording a false crash during teardown.
    pub stopping: bool,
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
    manager: &'a SessionManager,
    app: &'a AppHandle,
    profile_id: String,
    session_id: u64,
}

impl Drop for ReservationGuard<'_> {
    fn drop(&mut self) {
        self.manager
            .release_reservation(self.app, &self.profile_id, self.session_id);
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

fn should_watch_backend_failures(active: Option<(u64, bool)>, expected_session_id: u64) -> bool {
    matches!(active, Some((id, false)) if id == expected_session_id)
}

/// Polls the wrapper's failure sentinel while this exact session runs; each
/// name matching a declared backend becomes an informational `backend` activity
/// entry. Keyed on the session id and stops immediately once `stopping` is set,
/// so intentional Stop/Restart teardown never records a false crash.
fn spawn_backend_failure_watch(
    app: &AppHandle,
    profile_id: &str,
    session_id: u64,
    declared_backends: &[crate::profiles::schema::BackendDecl],
    failfile: PathBuf,
) {
    let app_c = app.clone();
    let profile_id = profile_id.to_string();
    let names = sanitized_backend_names(declared_backends);
    std::thread::spawn(move || {
        let manager = app_c.state::<SessionManager>();
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let active = manager
                .sessions
                .lock()
                .unwrap()
                .get(&profile_id)
                .map(|s| (s.session_id, s.stopping));
            if !should_watch_backend_failures(active, session_id) {
                return; // stopped, stopping, exited, or relaunched
            }
            for name in read_backend_failures(&failfile) {
                // The sentinel is writable from inside the sandbox, so only
                // declared backend names count.
                if !names.contains(&name) {
                    continue;
                }
                manager.record_synthetic_activity(
                    &app_c,
                    &profile_id,
                    ActivityOutcome::Info,
                    ActivityKind::Backend,
                    name.clone(),
                    Some(format!(
                        "Backend '{name}' exited unexpectedly — check its command in Launch → Backends"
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
                let denied_own_dir = entry.kind == ActivityKind::Files
                    && !entry.read_blocked
                    && entry.outcome == ActivityOutcome::Blocked;
                let denied_target = entry.target.clone();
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
                if denied_own_dir {
                    self.auto_allow_own_home_dir(app, profile_id, &denied_target);
                }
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

    fn insert_session(&self, profile_id: String, session: ActiveSession) {
        self.sessions.lock().unwrap().insert(profile_id, session);
        crate::bump_session_epoch();
    }

    fn remove_session_matching(&self, profile_id: &str, session_id: u64) -> bool {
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
            crate::bump_session_epoch();
        }
        removed
    }

    fn release_reservation(&self, app: &AppHandle, profile_id: &str, session_id: u64) {
        if self.remove_session_matching(profile_id, session_id) {
            crate::exit_if_idle(app);
        }
    }

    pub fn remove_session_if_id(&self, app: &AppHandle, profile_id: &str, session_id: u64) {
        if self.remove_session_matching(profile_id, session_id) {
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
        failfile: Option<PathBuf>,
        can_restart: bool,
    ) -> u64 {
        let session_id = self.allocate_session_id();
        let summary = session_summary(&profile, pid);

        self.insert_session(
            profile.id.clone(),
            ActiveSession {
                summary,
                control: Some(SessionControl::Bridge(cmd_tx)),
                runtime_profile: profile.clone(),
                session_id,
                bridge_can_restart: can_restart,
                stopping: false,
                pid_stamp: process_start_stamp(pid),
            },
        );
        // Headless `--run` bridges here instead of going through
        // launch_sandboxed, so the backend-failure watch is wired separately
        // (spec 2026-12-27-backend-failure-activity). The `--run` CLI resolved
        // the sentinel path (its env may differ from the daemon's) and removed
        // any stale file before spawning the sidecar, so the watch uses that
        // exact path.
        if let Some(failfile) = failfile {
            if !profile.backends.is_empty() {
                spawn_backend_failure_watch(
                    app,
                    &profile.id,
                    session_id,
                    &profile.backends,
                    failfile,
                );
            }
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
        let failfile = prepare_backend_failfile(&profile.id, true)
            .expect("has_backends=true always yields a failfile path");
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
        spawn_backend_failure_watch(app, &profile.id, session_id, &profile.backends, failfile);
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
                    bridge_can_restart: false,
                    stopping: false,
                    pid_stamp: None,
                },
            );
        }
        crate::bump_session_epoch();
        let _reservation = ReservationGuard {
            manager: self,
            app,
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

            self.insert_session(
                profile.id.clone(),
                ActiveSession {
                    summary: summary.clone(),
                    control: Some(SessionControl::Pipe(ctrl_tx)),
                    runtime_profile: profile.clone(),
                    session_id,
                    bridge_can_restart: false,
                    stopping: false,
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
            let mut sessions = self.sessions.lock().unwrap();
            let Some(s) = sessions.get_mut(profile_id) else {
                return Ok(());
            };
            // Mark stopping before signaling so the backend-failure watcher
            // does not report a backend killed during intentional teardown.
            s.stopping = true;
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
                signal_session_tree(pid, libc::SIGTERM);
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
                signal_session_tree(pid, libc::SIGKILL);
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
            self.remove_session_if_id(app, profile_id, session_id);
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

        self.insert_session(
            profile.id.clone(),
            ActiveSession {
                summary: summary.clone(),
                control: None,
                runtime_profile: profile.clone(),
                session_id,
                bridge_can_restart: false,
                stopping: false,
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

    /// Restart a running session with its saved profile. Bridged `--run`
    /// sessions that advertise `canRestart` are restarted in place by their
    /// owning CLI process so the terminal/TTY stays attached.
    pub fn restart_session(
        &self,
        app: &AppHandle,
        profile_id: &str,
    ) -> Result<SessionSummary, String> {
        let (old_session_id, bridge_restart) = {
            let mut sessions = self.sessions.lock().unwrap();
            let Some(s) = sessions.get_mut(profile_id) else {
                return Err("Application is not running".to_string());
            };
            s.stopping = true;
            let tx = match (&s.control, s.bridge_can_restart) {
                (Some(SessionControl::Bridge(tx)), true) => Some(tx.clone()),
                _ => None,
            };
            (s.session_id, tx)
        };

        if let Some(tx) = bridge_restart {
            return self.restart_bridge_session(
                profile_id,
                old_session_id,
                tx,
                Duration::from_secs(10),
            );
        }

        self.stop_session(app, profile_id)?;
        let profile = ProfileStore::from_default_paths()?.get(profile_id)?;
        self.launch_sandboxed(app, profile)
    }

    fn restart_bridge_session(
        &self,
        profile_id: &str,
        old_session_id: u64,
        tx: Sender<BridgeCommand>,
        timeout: Duration,
    ) -> Result<SessionSummary, String> {
        tx.send(BridgeCommand::Restart)
            .map_err(|_| "Failed to reach running launcher bridge".to_string())?;
        let deadline = std::time::Instant::now() + timeout;
        while std::time::Instant::now() < deadline {
            let next = self
                .sessions
                .lock()
                .unwrap()
                .get(profile_id)
                .filter(|s| s.session_id != old_session_id)
                .map(|s| s.summary.clone());
            if let Some(summary) = next {
                return Ok(summary);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Err("Timed out waiting for bridged app to restart".to_string())
    }

    pub fn allow_blocked_path(
        &self,
        app: &AppHandle,
        profile_id: &str,
        path: &str,
        read: bool,
    ) -> Result<(), String> {
        let trimmed = checked_allow_path(path)?;
        let grant = if read { PathGrant::Read } else { PathGrant::Write };
        let seccomp = resolve_seccomp_path(app);
        let store = ProfileStore::from_default_paths()?;
        let saved = store.update(profile_id, seccomp.as_deref(), |profile| {
            grant_blocked_path_on_profile(profile, &trimmed, grant)?;
            Ok(())
        })?;
        self.sync_running_session_profile(profile_id, &saved);
        // Filesystem enforcement is fixed at launch on both platforms, so no
        // live control swap: the persisted rule applies on next launch.
        let _ = app.emit("sandbox-it://profile-updated", &saved);
        Ok(())
    }

    /// Grant the app its own home folder when a denied write names one. The folder
    /// belongs to the app, so this needs no approval — the user is told afterwards.
    fn auto_allow_own_home_dir(&self, app: &AppHandle, profile_id: &str, path: &str) {
        let Some(home) = dirs::home_dir() else {
            return;
        };
        let profile = self
            .sessions
            .lock()
            .unwrap()
            .get(profile_id)
            .map(|s| s.runtime_profile.clone());
        let Some(profile) = profile else {
            return;
        };
        let names = crate::profiles::store::identity_names(&profile.name, &profile.target.command);
        let Some(candidate) = app_home_dir_candidate(path, &home, &names) else {
            return;
        };
        // Already granted: nothing to write and nothing new to report.
        if profile.own_data_dirs.iter().any(|d| d == &candidate) {
            return;
        }
        let target = home.join(candidate.trim_start_matches("~/"));
        // A symlinked own-dir could redirect the grant elsewhere; only real dirs auto-allow.
        if std::fs::symlink_metadata(&target)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
        {
            return;
        }
        let Ok(store) = ProfileStore::from_default_paths() else {
            return;
        };
        let mut changed = false;
        let saved = match store.update(profile_id, resolve_seccomp_path(app).as_deref(), |p| {
            // An explicit deny-write rule wins: never fight it.
            changed = grant_blocked_path_on_profile(p, &candidate, PathGrant::Write).unwrap_or(false);
            Ok(())
        }) {
            Ok(profile) => profile,
            Err(_) => return,
        };
        if !changed {
            return;
        }
        // Create the folder only once the grant is persisted, so a failed write
        // leaves no orphan dir behind.
        let _ = std::fs::create_dir_all(&target);
        // Keep the running session and the UI in step, exactly as the manual Allow does.
        self.sync_running_session_profile(profile_id, &saved);
        let _ = app.emit("sandbox-it://profile-updated", &saved);
        let _ = app.emit(
            "sandbox-it://own-dir-allowed",
            OwnDirAllowed {
                profile_id: profile_id.to_string(),
                app_name: profile.name.clone(),
                path: candidate.clone(),
            },
        );
        self.record_synthetic_activity(
            app,
            profile_id,
            ActivityOutcome::Info,
            ActivityKind::Files,
            candidate,
            Some("Allowed automatically — the app's own data folder".to_string()),
        );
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PathGrant {
    Read,
    Write,
}

/// Emitted when the sandbox config changed on its own so the app can function.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnDirAllowed {
    pub profile_id: String,
    pub app_name: String,
    pub path: String,
}

/// The app's own folder when a denied write names one: a direct child of `$HOME`
/// whose name is the app's. Nothing deeper — granting a parent would open the
/// whole tree — and nothing unrelated or sensitive.
fn app_home_dir_candidate(path: &str, home: &Path, names: &[String]) -> Option<String> {
    let mut rest = Path::new(path.trim()).strip_prefix(home).ok()?.components();
    let dir = rest.next()?.as_os_str().to_str()?;
    // Dot-directories are named after the app without its dot: `.pi-desktop` is
    // the folder of `pi-desktop`.
    let name = dir.strip_prefix('.').unwrap_or(dir);
    if rest.next().is_some()
        || name.contains('*')
        || name.contains('?')
        || name.contains('[')
        || name.contains(']')
        || name.contains('{')
        || name.contains('}')
        || crate::profiles::store::SENSITIVE_HOME_NAMES
            .iter()
            .any(|s| s.eq_ignore_ascii_case(name))
    {
        return None;
    }
    names
        .iter()
        .any(|n| n.eq_ignore_ascii_case(name))
        .then(|| format!("~/{dir}"))
}

/// Apply a user-approved blocked-path grant to `profile`, refusing write grants
/// covered by `denyWrite` (which beats `allowWrite` at launch) while allowing
/// read grants to carve out paths within `denyRead` on both Linux and macOS.
fn grant_blocked_path_on_profile(
    profile: &mut AppProfile,
    trimmed: &str,
    grant: PathGrant,
) -> Result<bool, String> {
    if grant == PathGrant::Write {
        let working_dir = expand_tilde_working_dir(
            profile.target.working_dir.as_deref(),
            dirs::home_dir().as_deref(),
        );
        if let Some(entry) = deny_covering(
            &profile.sandbox.filesystem.deny_write,
            trimmed,
            working_dir.as_deref(),
        ) {
            return Err(format!(
                "Path is covered by a deny-write rule (\"{}\"); remove it in the Files & folders tab first.",
                entry
            ));
        }
    }
    let changed = apply_path_allow_rule(profile, trimmed, grant);
    if changed {
        profile.customized = true;
    }
    Ok(changed)
}

/// Record a user-approved blocked path. `PathGrant::Read` grants read access
/// only; write grants also remember the path as the app's own data dir
/// (protected, re-merged on preset switch). Paths containing glob metacharacters
/// (`?`, `[`, `]`, `{`, `}`) are stored as literal entries so the runtime never
/// expands them into wider grants. Returns whether anything changed, so a
/// duplicate grant does not mark a clean profile customized.
fn apply_path_allow_rule(profile: &mut AppProfile, path: &str, grant: PathGrant) -> bool {
    if grant == PathGrant::Read {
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
        let updated = ProfileStore::from_default_paths()?.apply_preset(
            &id,
            category,
            &preset_id,
            seccomp.as_deref(),
        )?;
        let _ = app.emit("sandbox-it://profile-updated", &updated);
        if was_running {
            manager.restart_session(&app, &id)?;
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
        let presets = CustomPresetStore::from_default_paths()?;
        let preset = presets.get(&preset_id)?;
        let updated = ProfileStore::from_default_paths()?
            .apply_custom_preset(&id, &preset, seccomp.as_deref())?;
        let _ = app.emit("sandbox-it://profile-updated", &updated);
        if was_running {
            manager.restart_session(&app, &id)?;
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
        app.state::<SessionManager>().restart_session(&app, &id)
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
pub(crate) fn session_tree(root: u32) -> HashSet<u32> {
    let children = crate::proc_tree::children_of(&crate::proc_tree::parentage("/proc"));
    let mut tree = crate::proc_tree::descendants(root, &children);
    tree.insert(root);
    tree
}

#[cfg(target_os = "macos")]
pub(crate) fn session_tree(root: u32) -> HashSet<u32> {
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
pub(crate) fn session_tree(root: u32) -> HashSet<u32> {
    HashSet::from([root])
}

#[cfg(unix)]
pub(crate) fn signal_session_tree(root: u32, sig: libc::c_int) {
    for p in session_tree(root) {
        unsafe {
            libc::kill(p as libc::pid_t, sig);
        }
    }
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
        AppCategory, AppTarget, AppType, FilesystemConfig, LauncherState, NetworkConfig,
        SandboxRuntimeConfig,
    };

    #[test]
    fn test_app_home_dir_candidate_matches_only_app_named_home_dirs() {
        let home = Path::new("/home/u");
        let names = vec!["pi-desktop".to_string()];
        assert_eq!(
            app_home_dir_candidate("/home/u/.pi-desktop", home, &names),
            Some("~/.pi-desktop".to_string())
        );
        // Case-insensitive, and a dir that does not exist yet is still a candidate.
        assert_eq!(
            app_home_dir_candidate("/home/u/.Pi-Desktop", home, &names),
            Some("~/.Pi-Desktop".to_string())
        );
        // Nested, sibling, unrelated, sensitive, traversal and glob forms are rejected.
        for p in [
            "/home/u/.config/pi-desktop",
            "/home/u/other",
            "/home/u/.ssh",
            "/home/u/../etc",
            "/home/u/.pi*",
        ] {
            assert_eq!(app_home_dir_candidate(p, home, &names), None, "{p}");
        }
    }

    #[test]
    fn test_regranting_the_same_own_dir_reports_no_change() {
        let mut profile = dummy_profile(None);
        assert!(apply_path_allow_rule(&mut profile, "~/.pi-desktop", PathGrant::Write));
        assert!(
            !apply_path_allow_rule(&mut profile, "~/.pi-desktop", PathGrant::Write),
            "a repeated violation must not re-fire the notification"
        );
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
        apply_path_allow_rule(&mut profile, "/home/u/Secret", PathGrant::Read);
        apply_path_allow_rule(&mut profile, "/home/u/Secret", PathGrant::Read);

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
        assert!(!apply_path_allow_rule(&mut profile, "/home/u/Secret", PathGrant::Read));

        let mut write_profile = dummy_profile(None);
        apply_path_allow_rule(&mut write_profile, "/home/u/Secret", PathGrant::Write);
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
        apply_path_allow_rule(&mut profile, "/home/u/.config/App", PathGrant::Write);
        apply_path_allow_rule(&mut profile, "/home/u/.config/App", PathGrant::Write);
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
    fn test_should_watch_backend_failures_stops_when_stopping() {
        assert!(should_watch_backend_failures(Some((7, false)), 7));
        assert!(!should_watch_backend_failures(Some((7, true)), 7));
        assert!(!should_watch_backend_failures(Some((8, false)), 7));
        assert!(!should_watch_backend_failures(None, 7));
    }

    #[test]
    fn test_restart_bridge_session_sends_restart_and_waits_for_replacement() {
        let manager = SessionManager::default();
        let profile = dummy_profile(None);
        let (tx, rx) = mpsc::channel();
        manager.insert_session(
            profile.id.clone(),
            ActiveSession {
                summary: session_summary(&profile, 100),
                control: Some(SessionControl::Bridge(tx)),
                runtime_profile: profile.clone(),
                session_id: 1,
                bridge_can_restart: true,
                stopping: false,
                pid_stamp: None,
            },
        );

        let sessions_ref = Arc::clone(&manager.sessions);
        let replacement = profile.clone();
        let waiter = std::thread::spawn(move || {
            assert!(matches!(
                rx.recv_timeout(Duration::from_secs(1)),
                Ok(BridgeCommand::Restart)
            ));
            let (new_tx, _new_rx) = mpsc::channel();
            sessions_ref.lock().unwrap().insert(
                replacement.id.clone(),
                ActiveSession {
                    summary: session_summary(&replacement, 200),
                    control: Some(SessionControl::Bridge(new_tx)),
                    runtime_profile: replacement,
                    session_id: 2,
                    bridge_can_restart: true,
                    stopping: false,
                    pid_stamp: None,
                },
            );
        });

        let tx = match &manager.sessions.lock().unwrap().get(&profile.id).unwrap().control {
            Some(SessionControl::Bridge(tx)) => tx.clone(),
            _ => unreachable!(),
        };
        let summary = manager
            .restart_bridge_session(&profile.id, 1, tx, Duration::from_secs(2))
            .expect("restart should return replacement summary");
        waiter.join().unwrap();
        assert_eq!(summary.pid, 200);

        // Timeout when no replacement session registers.
        let (tx2, _rx2) = mpsc::channel();
        let err = manager
            .restart_bridge_session(&profile.id, 2, tx2, Duration::from_millis(80))
            .unwrap_err();
        assert!(err.contains("Timed out"), "{err}");
    }

    #[test]
    fn test_grant_blocked_path_allows_read_under_deny_read_and_blocks_write_under_deny_write() {
        let mut profile = dummy_profile(None);
        profile.sandbox.filesystem.deny_read = vec!["~/.aws".into()];
        profile.sandbox.filesystem.deny_write = vec!["~/.ssh".into()];

        // Read grant under denyRead succeeds (allowRead carves out denyRead).
        assert!(grant_blocked_path_on_profile(&mut profile, "~/.aws/creds", PathGrant::Read).unwrap());
        assert!(profile.customized);
        assert!(profile
            .sandbox
            .filesystem
            .allow_read
            .as_deref()
            .is_some_and(|list| list.iter().any(|e| entry_path(e) == "~/.aws/creds")));

        // Write grant under denyWrite is refused and leaves allowWrite untouched.
        let err = grant_blocked_path_on_profile(&mut profile, "~/.ssh/id_rsa", PathGrant::Write).unwrap_err();
        assert!(err.contains("deny-write"), "{err}");
        assert!(profile
            .sandbox
            .filesystem
            .allow_write
            .iter()
            .all(|e| entry_path(e) != "~/.ssh/id_rsa"));

        // Write grant under a path only in denyRead succeeds.
        assert!(grant_blocked_path_on_profile(&mut profile, "~/.aws/creds", PathGrant::Write).unwrap());
        assert!(profile
            .sandbox
            .filesystem
            .allow_write
            .iter()
            .any(|e| entry_path(e) == "~/.aws/creds"));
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
        apply_path_allow_rule(&mut profile, "/tmp/dir[1]", PathGrant::Write);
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
                bridge_can_restart: false,
                stopping: false,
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
        apply_path_allow_rule(&mut profile, "~/dotdir", PathGrant::Write);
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
