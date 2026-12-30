use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use tauri::{AppHandle, Manager};

#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
#[cfg(unix)]
use std::os::unix::io::FromRawFd;
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
#[cfg(unix)]
use std::os::unix::process::CommandExt;

use crate::profiles::store::ProfileStore;
use crate::sessions::{
    build_sidecar_args, create_pipe_pair, expand_tilde_working_dir, prepare_app_data_env,
    sidecar_pipe_preexec, BridgeCommand, SessionManager,
};
use crate::sidecar::resolve_sidecar_path_headless;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum BridgeClientMsg {
    Hello {
        #[serde(rename = "profileId")]
        profile_id: String,
        pid: u32,
        token: String,
        // Resolved by the --run CLI process (the same one that renders the
        // wrapper), so daemon and wrapper agree on the sentinel location even
        // when the two shells export different CLAUDE_CODE_TMPDIR/CLAUDE_TMPDIR.
        // Defaults to empty so older clients remain compatible during upgrades.
        #[serde(default)]
        failfile: String,
        #[serde(rename = "canRestart", default)]
        can_restart: bool,
    },
    SidecarEvent {
        line: String,
    },
}

#[cfg(unix)]
static BRIDGE_TOKEN: std::sync::OnceLock<String> = std::sync::OnceLock::new();

#[cfg(unix)]
fn bridge_token_path() -> Option<std::path::PathBuf> {
    crate::paths::daemon_socket_path()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("bridge-token")))
}

#[cfg(unix)]
fn read_bridge_token() -> Option<String> {
    bridge_token_path()
        .and_then(|p| fs::read_to_string(p).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

#[cfg(unix)]
fn generate_bridge_token() -> String {
    let mut bytes = [0u8; 16];
    let mut read = 0;
    if let Ok(mut f) = File::open("/dev/urandom") {
        use std::io::Read;
        while read < bytes.len() {
            match f.read(&mut bytes[read..]) {
                Ok(0) => break,
                Ok(n) => read += n,
                Err(_) => break,
            }
        }
    }
    if read < bytes.len() {
        // Fallback: time + pid — still unpredictable enough for a local socket.
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let pid = std::process::id();
        bytes = [
            (nanos >> 56) as u8,
            (nanos >> 48) as u8,
            (nanos >> 40) as u8,
            (nanos >> 32) as u8,
            (nanos >> 24) as u8,
            (nanos >> 16) as u8,
            (nanos >> 8) as u8,
            nanos as u8,
            (pid >> 24) as u8,
            (pid >> 16) as u8,
            (pid >> 8) as u8,
            pid as u8,
            0,
            0,
            0,
            0,
        ];
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum BridgeServerMsg {
    ControlLine { line: String },
    Stop,
    Restart,
}

#[cfg(unix)]
fn try_acquire_daemon_lock(lock_path: &Path) -> Option<File> {
    use std::os::unix::io::AsRawFd;
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .mode(0o600)
        .open(lock_path)
        .ok()?;
    let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    if rc == 0 {
        Some(file)
    } else {
        None
    }
}

#[cfg(unix)]
pub fn start_daemon_socket_server(app: AppHandle) -> bool {
    let Ok(sock_path) = crate::paths::daemon_socket_path() else {
        return false;
    };
    let Some(parent) = sock_path.parent() else {
        return false;
    };
    let _ = fs::create_dir_all(parent);
    let _ = fs::set_permissions(parent, fs::Permissions::from_mode(0o700));

    // Serialize daemon bind across concurrent `--run` launches so two hidden
    // GUIs cannot both pass the connect probe and overwrite each other's token
    // and socket. Held for the lifetime of the listener thread.
    let Some(lock_file) = try_acquire_daemon_lock(&parent.join("daemon.lock")) else {
        return false;
    };
    // A daemon already owns the socket. Binding would unlink its listener and
    // overwrite its token, stranding that GUI's tray and session bridge.
    if UnixStream::connect(&sock_path).is_ok() {
        return false;
    }
    // Per-daemon token: --run clients must present it in Hello, so a stray
    // local process cannot register a session or inject sidecar events.
    let token = BRIDGE_TOKEN.get_or_init(generate_bridge_token).clone();
    if let Some(token_path) = bridge_token_path() {
        let tmp_path = token_path.with_file_name(format!(
            "bridge-token.tmp.{}.{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let written = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&tmp_path)
            .and_then(|mut f| f.write_all(token.as_bytes()))
            .and_then(|()| fs::rename(&tmp_path, &token_path));
        if let Err(err) = written {
            let _ = fs::remove_file(&tmp_path);
            let _ = fs::remove_file(&token_path);
            eprintln!("sandbox-it: failed writing bridge token {}: {err}", token_path.display());
        }
    }
    let _ = fs::remove_file(&sock_path);

    let Ok(listener) = UnixListener::bind(&sock_path) else {
        return false;
    };
    let _ = fs::set_permissions(&sock_path, fs::Permissions::from_mode(0o600));

    std::thread::spawn(move || {
        let _lock = lock_file;
        for stream in listener.incoming().flatten() {
            let app_clone = app.clone();
            std::thread::spawn(move || {
                handle_bridge_client(app_clone, stream);
            });
        }
    });
    true
}

#[cfg(not(unix))]
pub fn start_daemon_socket_server(_app: AppHandle) -> bool {
    true
}

#[cfg(unix)]
fn handle_bridge_client(app: AppHandle, stream: UnixStream) {
    let Ok(writer_stream) = stream.try_clone() else {
        return;
    };
    let reader = BufReader::new(stream);
    let mut lines = reader.lines();

    let Some(Ok(first_line)) = lines.next() else {
        return;
    };
    let Ok(BridgeClientMsg::Hello {
        profile_id,
        pid,
        token,
        failfile,
        can_restart,
    }) = serde_json::from_str(&first_line)
    else {
        return;
    };
    if pid == 0 || BRIDGE_TOKEN.get().map(|t| t.as_str()) != Some(token.as_str()) {
        return;
    }

    let Ok(profile) = ProfileStore::from_default_paths().and_then(|s| s.get(&profile_id)) else {
        return;
    };

    let (cmd_tx, cmd_rx) = mpsc::channel::<BridgeCommand>();
    // Only the exact sentinel path for this profile is trusted: the watcher
    // unlinks whatever it reads, so a client-supplied path must not be able
    // to point it at an arbitrary file.
    let resolved_failfile = (!profile.backends.is_empty()).then(|| {
        let expected = crate::backends::backend_failfile_path(&profile_id);
        let candidate = std::path::PathBuf::from(&failfile);
        if candidate == expected {
            candidate
        } else {
            expected
        }
    });

    let manager = app.state::<SessionManager>();
    let Some(session_id) = manager.register_bridge_session(
        &app,
        profile,
        pid,
        cmd_tx,
        resolved_failfile,
        can_restart,
    ) else {
        return;
    };

    // Writer thread pushing ControlLine / Stop / Restart messages back to `--run` client
    std::thread::spawn(move || {
        let mut out = writer_stream;
        while let Ok(cmd) = cmd_rx.recv() {
            match cmd {
                BridgeCommand::ControlLine(line) => {
                    if let Ok(raw) = serde_json::to_string(&BridgeServerMsg::ControlLine { line }) {
                        if writeln!(out, "{raw}").is_err() || out.flush().is_err() {
                            break;
                        }
                    }
                }
                BridgeCommand::Stop => {
                    if let Ok(raw) = serde_json::to_string(&BridgeServerMsg::Stop) {
                        let _ = writeln!(out, "{raw}");
                        let _ = out.flush();
                    }
                    break;
                }
                BridgeCommand::Restart => {
                    if let Ok(raw) = serde_json::to_string(&BridgeServerMsg::Restart) {
                        let _ = writeln!(out, "{raw}");
                        let _ = out.flush();
                    }
                    break;
                }
            }
        }
    });

    for line in lines.map_while(Result::ok) {
        if let Ok(BridgeClientMsg::SidecarEvent { line: ev_line }) = serde_json::from_str(&line) {
            manager.handle_sidecar_line(&app, &profile_id, &ev_line);
        }
    }

    manager.remove_session_if_id(&app, &profile_id, session_id);
}

#[cfg(unix)]
/// Poll the daemon socket until it answers. A launcher starts the hidden GUI
/// asynchronously, so the first connect attempt usually misses.
fn wait_for_daemon_socket(sock_path: &Path, timeout: std::time::Duration) -> bool {
    let deadline = std::time::Instant::now() + timeout;
    loop {
        if UnixStream::connect(sock_path).is_ok() {
            return true;
        }
        if std::time::Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

#[cfg(unix)]
/// Start the GUI hidden so the tray (and Activity) exists while the app runs.
/// Detached into its own session: the launcher's TTY and its SIGHUP must not
/// take the tray down with it. If detaching fails the spawn fails, so the
/// caller falls back to the standalone sidecar instead of a tied-down GUI.
fn spawn_hidden_gui() -> std::io::Result<Child> {
    let mut cmd = Command::new(std::env::current_exe()?);
    cmd.arg("--hidden")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    unsafe {
        cmd.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    cmd.spawn()
}

#[cfg(unix)]
enum BridgeExit {
    Exited(i32),
    Restart,
}

#[cfg(unix)]
fn connect_or_start_daemon(sock_path: &Path) -> Option<UnixStream> {
    if let Ok(stream) = UnixStream::connect(sock_path) {
        return Some(stream);
    }
    // No GUI running: start one hidden so the tray is reachable, then wait for
    // its daemon socket.
    let mut child = spawn_hidden_gui().ok()?;
    // Reap it in the background: the launcher may outlive the GUI (the
    // standalone fallback runs to completion) and would otherwise leave a zombie.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    if !wait_for_daemon_socket(sock_path, std::time::Duration::from_secs(10)) {
        return None;
    }
    UnixStream::connect(sock_path).ok()
}

#[cfg(unix)]
pub fn run_headless_profile(profile_id: &str) -> i32 {
    loop {
        let store = match ProfileStore::from_default_paths() {
            Ok(s) => s,
            Err(e) => {
                eprintln!("sandbox-it: {e}");
                return 1;
            }
        };
        let mut profile = match store.get(profile_id) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("sandbox-it: {e}");
                return 1;
            }
        };
        // Headless runs must not re-save the profile (that would clobber
        // concurrent GUI edits), so normalize invariants in memory: the
        // wrapper derives its frontend args from target.parameters.
        crate::profiles::schema::sync_profile_invariants(&mut profile);

        let sidecar_path = match resolve_sidecar_path_headless() {
            Ok(p) => p,
            Err(e) => {
                eprintln!("sandbox-it: {e}");
                return 1;
            }
        };

        let runtime_path = match crate::paths::runtime_configs_dir() {
            Ok(dir) => dir.join(format!("{}.sandbox.json", profile.id)),
            Err(e) => {
                eprintln!("sandbox-it: {e}");
                return 1;
            }
        };

        // Ensure runtime .sandbox.json includes isolated per-profile app-data allowWrite,
        // preserving any previously resolved seccomp applyPath. Runtime only:
        // re-saving the whole profile would clobber concurrent GUI edits.
        let existing_seccomp = fs::read_to_string(&runtime_path)
            .ok()
            .and_then(|raw| serde_json::from_str::<crate::profiles::schema::SandboxRuntimeConfig>(&raw).ok())
            .and_then(|cfg| cfg.seccomp)
            .and_then(|s| s.apply_path)
            .map(std::path::PathBuf::from);
        if let Err(err) = store.write_runtime_only(&profile, existing_seccomp.as_deref()) {
            eprintln!("sandbox-it: {err}");
            return 1;
        }

        if profile.backends.is_empty() {
            let (cmd_str, cmd_args) = crate::sessions::apply_chromium_proxy_hint(
                &profile.target.command,
                &profile.target.args,
                profile.target.chromium_proxy_hint,
                profile.sandbox.network.disabled != Some(true),
            );
            profile.target.command = cmd_str;
            profile.target.args = cmd_args;
        } else {
            // Declared backends: the sidecar runs the wrapper that starts them inside
            // this sandbox and execs the app (same as the GUI path). The proxy hint
            // is applied inside the wrapper's exec, not here.
            let runtime_dir = match runtime_path.parent() {
                Some(dir) => dir,
                None => {
                    eprintln!("sandbox-it: no runtime dir for {}", profile.id);
                    return 1;
                }
            };
            let wrapper = match crate::backends::prepare_backend_wrapper(&profile, runtime_dir) {
                Ok(w) => w,
                Err(err) => {
                    eprintln!("sandbox-it: {err}");
                    return 1;
                }
            };
            profile.target.command = wrapper.script_path.display().to_string();
            profile.target.args = Vec::new();
            // Runtime config only — the stored profile stays untouched. Derived from
            // the original command so app-data allowWrite paths stay correct.
            if let Err(err) =
                store.write_runtime_only(&wrapper.runtime_profile, existing_seccomp.as_deref())
            {
                eprintln!("sandbox-it: {err}");
                return 1;
            }
        }

        let work_dir = expand_tilde_working_dir(
            profile.target.working_dir.as_deref(),
            dirs::home_dir().as_deref(),
        )
        .filter(|d| d.is_dir());

        #[cfg(unix)]
        if let Ok(sock_path) = crate::paths::daemon_socket_path() {
            if let Some(stream) = connect_or_start_daemon(&sock_path) {
                match run_with_tray_bridge(
                    &sidecar_path,
                    &runtime_path,
                    &profile,
                    work_dir.as_deref(),
                    stream,
                ) {
                    BridgeExit::Restart => continue,
                    BridgeExit::Exited(code) => return code,
                }
            }
        }

        // Standalone fallback: launch srt-sidecar directly preserving TTY/stdio
        let failfile =
            crate::backends::prepare_backend_failfile(&profile.id, !profile.backends.is_empty());
        let args = build_sidecar_args(&runtime_path, &profile, None, None);
        let mut cmd = Command::new(&sidecar_path);
        cmd.args(&args);
        prepare_app_data_env(&profile.id, profile.app_type, profile.use_host_app_data, &mut cmd);
        crate::paths::apply_effective_path_env(&mut cmd);
        if let Some(dir) = work_dir.as_deref() {
            cmd.current_dir(dir);
        }

        let code = match cmd.status() {
            Ok(status) => status.code().unwrap_or(1),
            Err(err) => {
                eprintln!("sandbox-it: failed to execute {}: {err}", sidecar_path.display());
                1
            }
        };
        if let Some(path) = failfile {
            for name in crate::backends::read_declared_backend_failures(&path, &profile.backends) {
                eprintln!(
                    "sandbox-it: backend '{name}' exited unexpectedly; check Launch → Backends"
                );
            }
        }
        return code;
    }
}

#[cfg(unix)]
fn run_with_tray_bridge(
    sidecar_path: &Path,
    runtime_path: &Path,
    profile: &crate::profiles::schema::AppProfile,
    work_dir: Option<&Path>,
    mut stream: UnixStream,
) -> BridgeExit {
    let Some(token) = read_bridge_token() else {
        eprintln!("sandbox-it: daemon bridge token missing; refusing to register session");
        return BridgeExit::Exited(1);
    };
    let Ok((events_r, events_w)) = create_pipe_pair() else {
        return BridgeExit::Exited(1);
    };
    let Ok((control_r, control_w)) = create_pipe_pair() else {
        unsafe {
            libc::close(events_r);
            libc::close(events_w);
        }
        return BridgeExit::Exited(1);
    };

    // Resolve the sentinel path once, in this process (the same resolution the
    // wrapper embeds), only when backends are declared.
    let failfile =
        crate::backends::prepare_backend_failfile(&profile.id, !profile.backends.is_empty());

    let args = build_sidecar_args(runtime_path, profile, Some(3), Some(4));
    let mut cmd = Command::new(sidecar_path);
    cmd.args(&args);
    prepare_app_data_env(&profile.id, profile.app_type, profile.use_host_app_data, &mut cmd);
    crate::paths::apply_effective_path_env(&mut cmd);
    if let Some(dir) = work_dir {
        cmd.current_dir(dir);
    }

    unsafe {
        cmd.pre_exec(sidecar_pipe_preexec(
            events_w, control_r, events_r, control_w, true,
        ));
    }

    let mut child: Child = match cmd.spawn() {
        Ok(c) => c,
        Err(err) => {
            unsafe {
                libc::close(events_r);
                libc::close(events_w);
                libc::close(control_r);
                libc::close(control_w);
            }
            eprintln!("sandbox-it: failed to start sidecar: {err}");
            return BridgeExit::Exited(1);
        }
    };

    unsafe {
        libc::close(events_w);
        libc::close(control_r);
    }

    let pid = child.id();
    if let Ok(hello) = serde_json::to_string(&BridgeClientMsg::Hello {
        profile_id: profile.id.clone(),
        pid,
        token,
        failfile: failfile
            .as_deref()
            .map(|p| p.display().to_string())
            .unwrap_or_default(),
        can_restart: true,
    }) {
        let _ = writeln!(stream, "{hello}");
        let _ = stream.flush();
    }

    let Ok(sock_reader_stream) = stream.try_clone() else {
        unsafe {
            libc::close(events_r);
            libc::close(control_w);
        }
        return BridgeExit::Exited(child.wait().ok().and_then(|s| s.code()).unwrap_or(1));
    };

    let restart_requested = Arc::new(AtomicBool::new(false));
    let restart_flag = Arc::clone(&restart_requested);
    let child_exited = Arc::new(AtomicBool::new(false));
    let exited_flag = Arc::clone(&child_exited);

    // Relay daemon control/stop/restart messages -> sidecar control_w
    std::thread::spawn(move || {
        let mut ctrl_file = unsafe { File::from_raw_fd(control_w) };
        let reader = BufReader::new(sock_reader_stream);
        for line in reader.lines().map_while(Result::ok) {
            if let Ok(msg) = serde_json::from_str::<BridgeServerMsg>(&line) {
                match msg {
                    BridgeServerMsg::ControlLine { line: ctrl } => {
                        if writeln!(ctrl_file, "{ctrl}").is_err() || ctrl_file.flush().is_err() {
                            break;
                        }
                    }
                    BridgeServerMsg::Stop => {
                        if !exited_flag.load(Ordering::SeqCst) {
                            crate::conflicts::signal_session_tree(pid, libc::SIGTERM);
                        }
                        break;
                    }
                    BridgeServerMsg::Restart => {
                        restart_flag.store(true, Ordering::SeqCst);
                        if !exited_flag.load(Ordering::SeqCst) {
                            crate::conflicts::signal_session_tree(pid, libc::SIGTERM);
                            for _ in 0..40 {
                                if exited_flag.load(Ordering::SeqCst) {
                                    break;
                                }
                                std::thread::sleep(std::time::Duration::from_millis(50));
                            }
                            if !exited_flag.load(Ordering::SeqCst) {
                                crate::conflicts::signal_session_tree(pid, libc::SIGKILL);
                            }
                        }
                        break;
                    }
                }
            }
        }
    });

    // Relay sidecar events_r -> daemon socket. If the tray exits, stop writing to
    // the socket but keep draining events_r so the sidecar does not hit EPIPE.
    let mut sock_writer = stream;
    let mut socket_alive = true;
    let ev_file = unsafe { File::from_raw_fd(events_r) };
    let ev_reader = BufReader::new(ev_file);
    for line in ev_reader.lines().map_while(Result::ok) {
        if !socket_alive {
            continue;
        }
        if let Ok(msg) = serde_json::to_string(&BridgeClientMsg::SidecarEvent { line }) {
            if writeln!(sock_writer, "{msg}").is_err() || sock_writer.flush().is_err() {
                socket_alive = false;
            }
        }
    }

    let code = child.wait().ok().and_then(|s| s.code()).unwrap_or(1);
    child_exited.store(true, Ordering::SeqCst);
    if restart_requested.load(Ordering::SeqCst) {
        BridgeExit::Restart
    } else {
        BridgeExit::Exited(code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn bridge_wire_messages_round_trip() {
        let hello = serde_json::to_string(&BridgeClientMsg::Hello {
            profile_id: "opencode".to_string(),
            pid: 4242,
            token: "tok".to_string(),
            failfile: "/tmp/agents/sandbox-it-opencode.backend.log.fails".to_string(),
            can_restart: true,
        })
        .unwrap();
        assert_eq!(
            hello,
            r#"{"type":"hello","profileId":"opencode","pid":4242,"token":"tok","failfile":"/tmp/agents/sandbox-it-opencode.backend.log.fails","canRestart":true}"#
        );
        assert!(matches!(
            serde_json::from_str::<BridgeClientMsg>(&hello).unwrap(),
            BridgeClientMsg::Hello { pid: 4242, can_restart: true, .. }
        ));

        // Older clients omitting failfile and canRestart still deserialize cleanly.
        let legacy_hello = r#"{"type":"hello","profileId":"opencode","pid":99,"token":"tok"}"#;
        assert!(matches!(
            serde_json::from_str::<BridgeClientMsg>(legacy_hello).unwrap(),
            BridgeClientMsg::Hello {
                pid: 99,
                ref failfile,
                can_restart: false,
                ..
            } if failfile.is_empty()
        ));

        let event = serde_json::to_string(&BridgeClientMsg::SidecarEvent {
            line: r#"{"type":"activity"}"#.to_string(),
        })
        .unwrap();
        assert!(matches!(
            serde_json::from_str::<BridgeClientMsg>(&event).unwrap(),
            BridgeClientMsg::SidecarEvent { .. }
        ));

        assert_eq!(
            serde_json::to_string(&BridgeServerMsg::Stop).unwrap(),
            r#"{"type":"stop"}"#
        );
        assert_eq!(
            serde_json::to_string(&BridgeServerMsg::Restart).unwrap(),
            r#"{"type":"restart"}"#
        );
        assert_eq!(
            serde_json::to_string(&BridgeServerMsg::ControlLine {
                line: "x".to_string()
            })
            .unwrap(),
            r#"{"type":"control_line","line":"x"}"#
        );
    }

    #[cfg(unix)]
    #[test]
    fn test_daemon_lock_prevents_concurrent_bind() {
        let dir = std::env::temp_dir().join(format!("sdd-daemon-lock-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let lock_path = dir.join("daemon.lock");

        let guard = try_acquire_daemon_lock(&lock_path).expect("first lock should succeed");
        assert!(
            try_acquire_daemon_lock(&lock_path).is_none(),
            "second concurrent lock must fail"
        );
        drop(guard);
        assert!(
            try_acquire_daemon_lock(&lock_path).is_some(),
            "lock should succeed after release"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn headless_run_fails_for_unknown_profile() {
        assert_eq!(run_headless_profile("definitely-no-such-profile"), 1);
    }

    #[cfg(unix)]
    #[test]
    fn test_wait_for_daemon_socket() {
        let dir = std::env::temp_dir().join(format!(
            "sdd-wait-socket-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("daemon.sock");

        assert!(!wait_for_daemon_socket(&path, Duration::from_millis(150)));

        let listener = UnixListener::bind(&path).unwrap();
        let join = std::thread::spawn(move || listener.incoming().next());
        assert!(wait_for_daemon_socket(&path, Duration::from_secs(2)));
        let _ = join.join();
        let _ = fs::remove_dir_all(&dir);
    }
}
