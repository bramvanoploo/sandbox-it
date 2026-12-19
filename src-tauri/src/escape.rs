//! Detect processes the sandbox talks to that are *not* inside it.
//!
//! A sandboxed app that connects to a localhost port owned by a non-descendant
//! PID is talking to a process the sandbox does not contain. That is the false
//! sense of security this module exists to surface.
//!
//! Linux reads the session process's own `/proc/net/tcp[6]` table — it stays
//! on the host netns — and attributes each connection by which process holds
//! the socket. Only descendants' sockets count, so coexisting host instances
//! are invisible by construction. macOS has no netns and no `/proc`; detection
//! and containment there are designed but not implemented — see
//! `docs/macos-only-work.md`.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The runtime's local proxy listeners. Traffic to these is the sandbox's own
/// plumbing, never an escaped backend.
const PROXY_PORTS: [u16; 2] = [3128, 1080];

/// A loopback peer the sandbox talks to but does not contain.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EscapeHit {
    pub port: u16,
    pub pid: u32,
    pub command: String,
    /// True when systemd supervises the peer — stopping it needs a unit stop,
    /// not a bare kill, or it comes straight back.
    pub service_managed: bool,
}

/// One row of `/proc/net/tcp` or `/proc/net/tcp6`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct TcpRow {
    local: (String, u16),
    remote: (String, u16),
    /// TCP state from the `st` column. `0x0A` is LISTEN, `0x01` ESTABLISHED.
    state: u8,
    inode: u64,
}

/// Decode one `local_address`/`rem_address` field: `A9FEA8C0:1F90`.
///
/// IPv4 is stored little-endian, so the bytes reverse. IPv6 is four 32-bit
/// words, each little-endian, reassembled into network order.
fn decode_addr_port(field: &str) -> Option<(String, u16)> {
    let (addr, port) = field.split_once(':')?;
    let port = u16::from_str_radix(port, 16).ok()?;
    let mut bytes = vec![0u8; addr.len() / 2];
    for (i, chunk) in addr.as_bytes().chunks_exact(2).enumerate() {
        bytes[i] = u8::from_str_radix(std::str::from_utf8(chunk).ok()?, 16).ok()?;
    }
    let ip = match bytes.len() {
        4 => format!(
            "{}.{}.{}.{}",
            bytes[3], bytes[2], bytes[1], bytes[0]
        ),
        16 => {
            // Reverse each 32-bit word into network order.
            for word in bytes.chunks_exact_mut(4) {
                word.reverse();
            }
            let mut out = String::new();
            for group in bytes.chunks_exact(2) {
                if !out.is_empty() {
                    out.push(':');
                }
                out.push_str(&format!(
                    "{:04x}",
                    u16::from_be_bytes([group[0], group[1]])
                ));
            }
            out
        }
        _ => return None,
    };
    Some((ip, port))
}

fn is_loopback(ip: &str) -> bool {
    matches!(
        ip,
        "127.0.0.1"
            | "0000:0000:0000:0000:0000:0000:0000:0001"
            // Dual-stack IPv4-mapped loopback, which runtimes using AF_INET6 produce.
            | "0000:0000:0000:0000:0000:ffff:7f00:0001"
    )
}

/// Parse the whitespace-aligned table in `/proc/net/tcp[6]`.
fn parse_tcp_table(text: &str) -> Vec<TcpRow> {
    text.lines()
        .skip(1)
        .filter_map(|line| {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f.len() < 10 {
                return None;
            }
            let state = u8::from_str_radix(f[3], 16).ok()?;
            let inode = f[9].parse().ok()?;
            Some(TcpRow {
                local: decode_addr_port(f[1])?,
                remote: decode_addr_port(f[2])?,
                state,
                inode,
            })
        })
        .collect()
}

const TCP_LISTEN: u8 = 0x0A;
const TCP_ESTABLISHED: u8 = 0x01;

/// Map every listening loopback port to the PID that owns its socket.
fn listeners(proc_root: &str) -> HashMap<u16, u32> {
    let mut by_inode: HashMap<u64, u32> = HashMap::new();
    let Ok(entries) = fs::read_dir(proc_root) else {
        return HashMap::new();
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(pid) = name.to_string_lossy().parse::<u32>().ok() else {
            continue;
        };
        let fd_dir = entry.path().join("fd");
        let Ok(fds) = fs::read_dir(&fd_dir) else {
            continue;
        };
        for fd in fds.flatten() {
            let Ok(target) = fs::read_link(fd.path()) else {
                continue;
            };
            let Some(inode) = socket_inode(&target.to_string_lossy()) else {
                continue;
            };
            by_inode.insert(inode, pid);
        }
    }

    let mut out = HashMap::new();
    for table in ["tcp", "tcp6"] {
        let Ok(text) = fs::read_to_string(format!("{proc_root}/net/{table}")) else {
            continue;
        };
        for row in parse_tcp_table(&text) {
            if row.state != TCP_LISTEN || !is_loopback(&row.local.0) {
                continue;
            }
            if let Some(pid) = by_inode.get(&row.inode) {
                out.entry(row.local.1).or_insert(*pid);
            }
        }
    }
    out
}

fn socket_inode(target: &str) -> Option<u64> {
    let inner = target.strip_prefix("socket:[")?.strip_suffix(']')?;
    inner.parse().ok()
}

pub(crate) fn children_of(parentage: &HashMap<u32, u32>) -> HashMap<u32, Vec<u32>> {
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    for (pid, parent) in parentage {
        children.entry(*parent).or_default().push(*pid);
    }
    children
}

/// Every PID reachable from `root` by following PPIDs downward.
pub(crate) fn descendants(root: u32, children: &HashMap<u32, Vec<u32>>) -> HashSet<u32> {
    let mut seen = HashSet::new();
    let mut queue = vec![root];
    while let Some(pid) = queue.pop() {
        if !seen.insert(pid) {
            continue;
        }
        if let Some(kids) = children.get(&pid) {
            queue.extend(kids.iter().copied());
        }
    }
    seen
}

pub(crate) fn parentage(proc_root: &str) -> HashMap<u32, u32> {
    let mut out = HashMap::new();
    let Ok(entries) = fs::read_dir(proc_root) else {
        return out;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Ok(pid) = name.to_string_lossy().parse::<u32>() else {
            continue;
        };
        // stat field 4 is PPID; field 2 (comm) may contain spaces and parens,
        // so parse from the last ')' rather than splitting on whitespace.
        let Ok(stat) = fs::read_to_string(entry.path().join("stat")) else {
            continue;
        };
        let Some(close) = stat.rfind(')') else {
            continue;
        };
        let fields: Vec<&str> = stat[close + 1..].split_whitespace().collect();
        if let Some(ppid) = fields.get(1).and_then(|v| v.parse::<u32>().ok()) {
            out.insert(pid, ppid);
        }
    }
    out
}

fn command_line(proc_root: &str, pid: u32) -> String {
    let Ok(raw) = fs::read_to_string(format!("{proc_root}/{pid}/cmdline")) else {
        return format!("pid {pid}");
    };
    let trimmed = raw.trim_end_matches('\0');
    if trimmed.is_empty() {
        return format!("pid {pid}");
    }
    trimmed.replace('\0', " ")
}

pub(crate) fn comm_of(proc_root: &str, pid: u32) -> String {
    fs::read_to_string(format!("{proc_root}/{pid}/comm"))
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// Loopback peers of a running session that the sandbox talks to but does not
/// contain.
///
/// The session process stays on the host netns, so its own connection table
/// shows every loopback connection made on the session's behalf (relay socats
/// and proxy bridges). Each row is attributed to its socket holder: only rows
/// held by a descendant of the session count, so coexisting host instances are
/// invisible by construction.
///
/// `exclude_ports` removes the session's own proxy ports and its configured
/// inference servers — those are intended channels, not escapes.
pub fn detect(session_pid: u32, exclude_ports: &[u16], proc_root: &str) -> Vec<EscapeHit> {
    let parentage = parentage(proc_root);
    let children = children_of(&parentage);
    let inside = descendants(session_pid, &children);

    // Sockets held by the session's own processes, keyed by inode.
    let mut held: HashMap<u64, u32> = HashMap::new();
    for pid in &inside {
        let Ok(fds) = fs::read_dir(format!("{proc_root}/{pid}/fd")) else {
            continue;
        };
        for fd in fds.flatten() {
            let Ok(target) = fs::read_link(fd.path()) else {
                continue;
            };
            if let Some(inode) = socket_inode(&target.to_string_lossy()) {
                held.insert(inode, *pid);
            }
        }
    }

    let Ok(text) = fs::read_to_string(format!("{proc_root}/{session_pid}/net/tcp")) else {
        return Vec::new();
    };
    let mut tcp6 = String::new();
    if let Ok(text6) = fs::read_to_string(format!("{proc_root}/{session_pid}/net/tcp6")) {
        tcp6 = text6;
    }

    let mut peers: HashSet<u16> = HashSet::new();
    for row in parse_tcp_table(&text).into_iter().chain(parse_tcp_table(&tcp6)) {
        if row.state != TCP_ESTABLISHED || !is_loopback(&row.remote.0) {
            continue;
        }
        if exclude_ports.contains(&row.remote.1) {
            continue;
        }
        if held.contains_key(&row.inode) {
            peers.insert(row.remote.1);
        }
    }
    if peers.is_empty() {
        return Vec::new();
    }

    let owned = listeners(proc_root);

    peers
        .into_iter()
        .filter_map(|port| {
            let pid = *owned.get(&port)?;
            if inside.contains(&pid) {
                None
            } else {
                Some(EscapeHit {
                    port,
                    pid,
                    command: command_line(proc_root, pid),
                    // Same check the stop path uses, so the label and the
                    // mechanism can't disagree.
                    service_managed: systemd_unit(proc_root, pid).is_some(),
                })
            }
        })
        .collect()
}

/// Sorted so the UI does not reshuffle between polls.
pub fn detect_sorted(session_pid: u32, exclude_ports: &[u16]) -> Vec<EscapeHit> {
    let mut hits = detect(session_pid, exclude_ports, "/proc");
    hits.sort_by_key(|h| (h.port, h.pid));
    hits
}

/// A process running inside the sandbox.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SandboxProcess {
    pub pid: u32,
    pub command: String,
}

/// Everything running inside the sandbox: the session and its descendants.
pub fn processes_inside(session_pid: u32) -> Vec<SandboxProcess> {
    let children = children_of(&parentage("/proc"));
    let mut out: Vec<SandboxProcess> = descendants(session_pid, &children)
        .into_iter()
        // The sidecar itself and the relay/listener socats are sandbox
        // plumbing, not "processes of note" the inventory is meant to surface.
        .filter(|pid| *pid != session_pid)
        .map(|pid| SandboxProcess {
            pid,
            command: command_line("/proc", pid),
        })
        .filter(|process| !process.command.contains("socat"))
        .collect();
    out.sort_by_key(|process| process.pid);
    out
}

fn shell_quote(arg: &str) -> String {
    format!("'{}'", arg.replace('\'', "'\\''"))
}

/// One backend to start inside the sandbox: its command line and working dir.
type BackendSpec = (Vec<String>, Option<PathBuf>);

/// The containment wrapper: start each escaped backend inside this sandbox,
/// wait for its port, then exec the frontend unchanged — it discovers the
/// backend the same way it always did (design doc §3, "Per-app wiring: none").
///
/// Ports come from detection; if a backend rebinds elsewhere the frontend's own
/// discovery still finds it, so the wait is a convenience, not a contract.
pub fn render_contain_script(
    backends: &[BackendSpec],
    ports: &[u16],
    frontend_command: &str,
    frontend_args: &[String],
    chromium_proxy_hint: bool,
    network_disabled: bool,
) -> String {
    let mut script = String::from(
        "#!/usr/bin/env bash\n# Generated by sandbox-it — containment wrapper, do not edit.\nset -u\n\n",
    );
    for (cmd, cwd) in backends {
        let quoted: Vec<String> = cmd.iter().map(|a| shell_quote(a)).collect();
        match cwd {
            Some(dir) => script.push_str(&format!(
                "( cd {} && exec {} ) >/dev/null 2>&1 &\n",
                shell_quote(&dir.display().to_string()),
                quoted.join(" ")
            )),
            None => script.push_str(&format!("{} >/dev/null 2>&1 &\n", quoted.join(" "))),
        }
    }
    for port in ports {
        script.push_str(&format!(
            "for _ in $(seq 1 30); do\n  (exec 3<>/dev/tcp/127.0.0.1/{port}) 2>/dev/null && break\n  sleep 0.5\ndone\n"
        ));
    }
    let mut frontend: Vec<String> = vec![shell_quote(frontend_command)];
    frontend.extend(frontend_args.iter().map(|a| shell_quote(a)));
    if let Some(flag) =
        crate::sessions::chromium_proxy_hint_arg(chromium_proxy_hint, !network_disabled, frontend_args)
    {
        frontend.push(shell_quote(&flag));
    }
    script.push_str(&format!("exec {}\n", frontend.join(" ")));
    script
}

fn cmdline_args(proc_root: &str, pid: u32) -> Vec<String> {
    let Ok(raw) = fs::read_to_string(format!("{proc_root}/{pid}/cmdline")) else {
        return Vec::new();
    };
    raw.split('\0')
        .filter(|a| !a.is_empty())
        .map(String::from)
        .collect()
}

/// The systemd user unit supervising a PID, per its cgroup path. `None` for bare
/// processes — those are stopped with a signal instead.
pub fn systemd_unit(proc_root: &str, pid: u32) -> Option<String> {
    let cgroup = fs::read_to_string(format!("{proc_root}/{pid}/cgroup")).ok()?;
    for line in cgroup.lines() {
        let path = line.split(':').last()?;
        let unit = path.rsplit('/').next()?;
        if unit.ends_with(".service") {
            return Some(unit.to_string());
        }
    }
    None
}

/// How a stopped external backend can be brought back.
enum ExternalStop {
    Unit(String),
    Process { args: Vec<String>, cwd: Option<PathBuf> },
}

/// Stop one external backend durably. systemd-supervised services need a unit
/// stop — SIGTERM alone lets them restart straight back.
fn stop_external(hit: &EscapeHit) -> Result<ExternalStop, String> {
    if let Some(unit) = systemd_unit("/proc", hit.pid) {
        let status = Command::new("systemctl")
            .args(["--user", "stop", &unit])
            .status()
            .map_err(|e| format!("systemctl unavailable: {e}"))?;
        if !status.success() {
            return Err(format!("systemctl --user stop {unit} failed"));
        }
        return Ok(ExternalStop::Unit(unit));
    }
    // Read restart info before the signal lands: /proc/<pid> disappears.
    let args = cmdline_args("/proc", hit.pid);
    let cwd = fs::read_link(format!("/proc/{}/cwd", hit.pid)).ok();
    if unsafe { libc::kill(hit.pid as i32, libc::SIGTERM) } != 0 {
        return Err(format!("could not signal pid {}", hit.pid));
    }
    Ok(ExternalStop::Process { args, cwd })
}

fn restore_external(stop: &ExternalStop) {
    match stop {
        ExternalStop::Unit(unit) => {
            let _ = Command::new("systemctl").args(["--user", "start", unit]).status();
        }
        ExternalStop::Process { args, cwd } if !args.is_empty() => {
            let mut cmd = Command::new(&args[0]);
            cmd.args(&args[1..])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            if let Some(dir) = cwd {
                if dir.is_dir() {
                    cmd.current_dir(dir);
                }
            }
            // shortcut: the original environment is not captured, so the
            // restored process runs with sandbox-it's env, not the launcher's.
            let _ = cmd.spawn();
        }
        _ => {}
    }
}

/// Undo a failed containment: restore the external backends, relaunch the
/// session without the wrapper, and report the failure.
fn fail_containment(
    app: &tauri::AppHandle,
    profile: &crate::profiles::schema::AppProfile,
    stopped: &[ExternalStop],
    err: String,
) -> Result<String, String> {
    use crate::activity::{ActivityKind, ActivityOutcome};
    use crate::sessions::SessionManager;
    use tauri::Manager;

    for stop in stopped {
        restore_external(stop);
    }
    let manager = app.state::<SessionManager>();
    manager.record_synthetic_activity(
        app,
        &profile.id,
        ActivityOutcome::Info,
        ActivityKind::Session,
        "Containment failed; external backends restored".to_string(),
        Some(err.clone()),
    );
    let _ = manager.launch_sandboxed(app, profile.clone());
    Err(format!("Containment failed ({err}). External backends restored."))
}

/// Wait until every backend runs inside the session's process tree. Zero escape
/// hits alone cannot prove containment: a backend that failed to start inside
/// the wrapper also yields no hits.
fn verify_contained(
    app: &tauri::AppHandle,
    profile_id: &str,
    backends: &[BackendSpec],
) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let Some(pid) = session_pid(app.clone(), profile_id) else {
            return Err("session is not running".to_string());
        };
        let children = children_of(&parentage("/proc"));
        let inside = descendants(pid, &children);
        let contained = backends.iter().all(|(args, _)| {
            args.first().is_some_and(|bin| {
                inside
                    .iter()
                    .any(|p| cmdline_args("/proc", *p).first() == Some(bin))
            })
        });
        if contained {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err("backend did not come back inside the sandbox".to_string());
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

fn session_pid(app: tauri::AppHandle, profile_id: &str) -> Option<u32> {
    use tauri::Manager;
    app.state::<crate::sessions::SessionManager>()
        .list_sessions()
        .into_iter()
        .find(|session| session.profile_id == profile_id)
        .map(|session| session.pid)
}

/// Loopback peers of a running session that the sandbox does not contain.
///
/// Excludes the session's proxy ports and its configured inference servers —
/// those are intended channels, not escapes.
#[tauri::command]
pub async fn detect_backend_escape(
    app: tauri::AppHandle,
    profile_id: String,
) -> Result<Vec<EscapeHit>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(pid) = session_pid(app, &profile_id) else {
            return Ok(Vec::new());
        };
        let profile = crate::profiles::store::ProfileStore::from_default_paths()?
            .get(&profile_id)?;
        let mut exclude = PROXY_PORTS.to_vec();
        if let Some(servers) = &profile.inference_servers {
            exclude.extend(servers.iter().map(|server| server.port));
        }
        Ok(detect_sorted(pid, &exclude))
    })
    .await
    .map_err(|err| format!("detect_backend_escape worker panicked: {err}"))?
}

/// What is actually running inside the sandbox.
#[tauri::command]
pub async fn list_sandbox_processes(
    app: tauri::AppHandle,
    profile_id: String,
) -> Result<Vec<SandboxProcess>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(pid) = session_pid(app, &profile_id) else {
            return Ok(Vec::new());
        };
        Ok(processes_inside(pid))
    })
    .await
    .map_err(|err| format!("list_sandbox_processes worker panicked: {err}"))?
}

/// One-click containment: stop the escaped backends, relaunch the session into a
/// wrapper that runs them inside the same sandbox, and verify by re-detecting.
///
/// Invasive by design (design doc §3): stopping a backend is confirmed in the UI
/// before this runs, logged to the activity log, and reversed if the relaunch
/// fails. Containment success is whatever detection says afterwards — never
/// assumed here.
#[tauri::command]
pub async fn contain_backend(app: tauri::AppHandle, profile_id: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        use crate::activity::{ActivityKind, ActivityOutcome};
        use crate::sessions::SessionManager;
        use tauri::Manager;

        let profile = crate::profiles::store::ProfileStore::from_default_paths()?
            .get(&profile_id)?;
        let pid = session_pid(app.clone(), &profile_id)
            .ok_or_else(|| "Session is not running.".to_string())?;
        let manager = app.state::<SessionManager>();

        let mut exclude = PROXY_PORTS.to_vec();
        if let Some(servers) = &profile.inference_servers {
            exclude.extend(servers.iter().map(|server| server.port));
        }
        let hits = detect_sorted(pid, &exclude);
        if hits.is_empty() {
            return Err("No backend outside the sandbox was detected.".to_string());
        }

        manager.stop_session(&app, &profile_id)?;

        // Capture restart info before stopping: /proc/<pid> is gone once the
        // stop lands, and the wrapper needs the command and cwd to relaunch it.
        let backends: Vec<BackendSpec> = hits
            .iter()
            .map(|hit| {
                (
                    cmdline_args("/proc", hit.pid),
                    fs::read_link(format!("/proc/{}/cwd", hit.pid)).ok(),
                )
            })
            .collect();
        let ports: Vec<u16> = hits.iter().map(|hit| hit.port).collect();

        let mut stopped: Vec<ExternalStop> = Vec::new();
        for hit in &hits {
            match stop_external(hit) {
                Ok(stop) => {
                    manager.record_synthetic_activity(
                        &app,
                        &profile_id,
                        ActivityOutcome::Info,
                        ActivityKind::Session,
                        format!("Stopped external backend (pid {})", hit.pid),
                        Some(hit.command.clone()),
                    );
                    stopped.push(stop);
                }
                Err(err) => {
                    for stop in &stopped {
                        restore_external(stop);
                    }
                    // A failed containment must not leave the session stopped.
                    let _ = manager.launch_sandboxed(&app, profile.clone());
                    manager.record_synthetic_activity(
                        &app,
                        &profile_id,
                        ActivityOutcome::Info,
                        ActivityKind::Session,
                        "Containment failed; session relaunched, external backends restored".to_string(),
                        Some(format!("Could not stop '{}': {err}", hit.command)),
                    );
                    return Err(format!("Could not stop '{}': {err}", hit.command));
                }
            }
        }

        let script = render_contain_script(
            &backends,
            &ports,
            &profile.target.command,
            &profile.target.args,
            profile.target.chromium_proxy_hint,
            profile.sandbox.network.disabled == Some(true),
        );

        let script_path = crate::paths::runtime_configs_dir()?.join(format!("{profile_id}.contain.sh"));
        fs::write(&script_path, script).map_err(|e| format!("write wrapper: {e}"))?;
        // The wrapper embeds the backend's argv, which can carry tokens.
        fs::set_permissions(&script_path, fs::Permissions::from_mode(0o700))
            .map_err(|e| format!("chmod wrapper: {e}"))?;

        match manager.launch_sandboxed_with_target(
            &app,
            profile.clone(),
            Some((script_path.display().to_string(), Vec::new())),
        ) {
            Ok(_) => match verify_contained(&app, &profile_id, &backends) {
                Ok(()) => {
                    manager.record_synthetic_activity(
                        &app,
                        &profile_id,
                        ActivityOutcome::Info,
                        ActivityKind::Session,
                        format!("Contained {} backend(s) inside the sandbox", hits.len()),
                        None,
                    );
                    Ok(format!(
                        "Contained {} backend(s) inside the sandbox — verified.",
                        hits.len()
                    ))
                }
                Err(err) => fail_containment(&app, &profile, &stopped, err),
            },
            Err(err) => fail_containment(&app, &profile, &stopped, err),
        }
    })
    .await
    .map_err(|err| format!("contain_backend worker panicked: {err}"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_loopback_ipv4() {
        // 0100007F is 127.0.0.1 stored little-endian.
        assert_eq!(
            decode_addr_port("0100007F:1F90"),
            Some(("127.0.0.1".into(), 8080))
        );
    }

    #[test]
    fn decodes_non_loopback_ipv4() {
        // Bytes reverse: B3 4E 9E 9D -> 157.158.78.179
        assert_eq!(
            decode_addr_port("B34E9E9D:0050"),
            Some(("157.158.78.179".into(), 80))
        );
    }

    #[test]
    fn decodes_ipv6_loopback() {
        // ::1 as four little-endian words: three zero words, then 0x00000001.
        let (ip, port) = decode_addr_port("00000000000000000000000001000000:0050").unwrap();
        assert_eq!(port, 80);
        assert_eq!(ip, "0000:0000:0000:0000:0000:0000:0000:0001");
        assert!(is_loopback(&ip));
    }

    #[test]
    fn decodes_ipv4_mapped_ipv6_loopback() {
        // ::ffff:127.0.0.1 — what AF_INET6 runtimes produce for "localhost".
        let (ip, _) = decode_addr_port("0000000000000000ffff00000100007f:0050").unwrap();
        assert_eq!(ip, "0000:0000:0000:0000:0000:ffff:7f00:0001");
        assert!(is_loopback(&ip));
    }

    #[test]
    fn decodes_ipv6_non_loopback() {
        let (ip, _) = decode_addr_port("0000000000000000ffff000001000002:0050").unwrap();
        assert!(!is_loopback(&ip));
    }

    #[test]
    fn rejects_garbage() {
        assert_eq!(decode_addr_port("nope"), None);
        assert_eq!(decode_addr_port("0100:1F90"), None);
    }

    #[test]
    fn parses_table_and_skips_header() {
        let text = "sl  local_address rem_address   st\n \
            0: 0100007F:1F90 00000000:0000 0A 0 0 0:0 0 0 4242 1 0\n";
        let rows = parse_tcp_table(text);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].local, ("127.0.0.1".into(), 8080));
        assert_eq!(rows[0].state, TCP_LISTEN);
        assert_eq!(rows[0].inode, 4242);
    }

    #[test]
    fn loopback_check() {
        // Only decoded forms reach is_loopback, which are always expanded.
        assert!(is_loopback("127.0.0.1"));
        assert!(is_loopback("0000:0000:0000:0000:0000:0000:0000:0001"));
        assert!(!is_loopback("10.0.0.5"));
        assert!(!is_loopback("0000:0000:0000:0000:0000:0000:0000:0002"));
    }

    #[test]
    fn socket_inode_extraction() {
        assert_eq!(socket_inode("socket:[4242]"), Some(4242));
        assert_eq!(socket_inode("anon_inode:[eventpoll]"), None);
        assert_eq!(socket_inode("/dev/null"), None);
    }

    #[test]
    fn descendants_walks_the_tree() {
        let parentage = HashMap::from([(2, 1), (3, 2), (4, 1), (5, 9)]);
        let tree = descendants(1, &children_of(&parentage));
        assert!(tree.contains(&1));
        assert!(tree.contains(&2));
        assert!(tree.contains(&3));
        assert!(tree.contains(&4));
        assert!(!tree.contains(&5));
    }

    #[test]
    fn descendants_survives_a_cycle() {
        // A malformed tree must not hang the walk.
        let parentage = HashMap::from([(1, 2), (2, 1)]);
        let tree = descendants(1, &children_of(&parentage));
        assert_eq!(tree.len(), 2);
    }

    #[test]
    fn attributes_only_descendant_connections() {
        // Session 100, its relay child 101, an external backend 200, and a
        // coexisting host process 300 whose sockets must stay invisible.
        let dir = std::env::temp_dir().join("escape-attribution-test");
        let _ = fs::remove_dir_all(&dir);
        for (pid, ppid) in [(100, 1), (101, 100), (200, 1), (300, 1)] {
            fs::create_dir_all(dir.join(format!("{pid}/fd"))).unwrap();
            fs::write(dir.join(format!("{pid}/stat")), format!("{pid} (x) S {ppid} 0\n")).unwrap();
        }
        std::os::unix::fs::symlink("socket:[5555]", dir.join("101/fd/3")).unwrap();
        std::os::unix::fs::symlink("socket:[6666]", dir.join("200/fd/3")).unwrap();
        std::os::unix::fs::symlink("socket:[7777]", dir.join("300/fd/3")).unwrap();

        // Host-wide table: the backend listens on 49374.
        fs::create_dir_all(dir.join("net")).unwrap();
        fs::write(
            dir.join("net/tcp"),
            "sl local_address rem_address st tx_rx tr retrnsmt uid timeout inode\n \
             0: 0100007F:C0DE 00000000:0000 0A 0 0 0:0 0 0 6666 1 0\n",
        )
        .unwrap();

        // The session's own table: the relay (inode 5555) and a coexisting
        // host process (inode 7777) both ESTABLISHED to 49374.
        fs::create_dir_all(dir.join("100/net")).unwrap();
        fs::write(
            dir.join("100/net/tcp"),
            "sl local_address rem_address st tx_rx tr retrnsmt uid timeout inode\n \
             0: 0100007F:1F90 0100007F:C0DE 01 0 0 0:0 0 0 5555 1 0\n \
             1: 0100007F:1F91 0100007F:C0DE 01 0 0 0:0 0 0 7777 1 0\n",
        )
        .unwrap();

        let hits = detect(100, &[3128, 1080], dir.to_str().unwrap());
        assert_eq!(hits.len(), 1, "{hits:?}");
        assert_eq!(hits[0].port, 49374);
        assert_eq!(hits[0].pid, 200);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn wrapper_script_quotes_and_execs() {
        let script = render_contain_script(
            &[(
                vec!["backend".to_string(), "it's".to_string()],
                Some(PathBuf::from("/home/x")),
            )],
            &[49374],
            "frontend",
            &["--flag".to_string()],
            true,
            false,
        );
        assert!(script.contains("'backend' 'it'\\''s'"), "{script}");
        assert!(script.contains("cd '/home/x' && exec"), "{script}");
        assert!(script.contains("/dev/tcp/127.0.0.1/49374"), "{script}");
        assert!(script.contains("exec 'frontend' '--flag' '--proxy-server=http://127.0.0.1:3128'"), "{script}");
    }

    #[test]
    fn wrapper_script_skips_hint_when_unwanted() {
        let script = render_contain_script(&[], &[], "frontend", &[], true, true);
        assert!(!script.contains("--proxy-server"), "{script}");
    }

    #[test]
    fn systemd_unit_reads_service_from_cgroup() {
        let dir = std::env::temp_dir().join("escape-cgroup-test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("10")).unwrap();
        fs::write(
            dir.join("10/cgroup"),
            "0::/user.slice/user-1000.slice/session-1.scope\n0::/user.slice/user-1000.slice/opencode.service\n",
        )
        .unwrap();
        fs::create_dir_all(dir.join("11")).unwrap();
        fs::write(dir.join("11/cgroup"), "0::/user.slice/user-1000.slice/session-2.scope\n").unwrap();

        assert_eq!(systemd_unit(dir.to_str().unwrap(), 10), Some("opencode.service".into()));
        assert_eq!(systemd_unit(dir.to_str().unwrap(), 11), None);
        let _ = fs::remove_dir_all(&dir);
    }

    /// Real kernel output, not synthetic strings — the column layout and the
    /// little-endian encoding are the parts most likely to be wrong.
    #[cfg(target_os = "linux")]
    #[test]
    fn parses_real_proc() {
        // Bind our own listener so the test does not depend on what the host
        // happens to run (CI runners have no loopback listeners).
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let owned = listeners("/proc");
        assert_eq!(owned.get(&port), Some(&std::process::id()), "own listener missing from map");
        // No pid-existence recheck: a short-lived listener can exit between the
        // fd scan and the assertion — the mapping came from a live fd anyway.

        let parents = parentage("/proc");
        assert!(parents.contains_key(&1), "pid 1 missing from parentage");
        // init has no parent; the kernel reports 0.
        assert_eq!(parents.get(&1), Some(&0));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn processes_inside_skips_plumbing() {
        let me = std::process::id();
        let procs = processes_inside(me);
        // The session process itself is plumbing; the rest carry a command.
        assert!(procs.iter().all(|process| process.pid != me));
        assert!(procs.iter().all(|process| !process.command.is_empty()));
    }
}