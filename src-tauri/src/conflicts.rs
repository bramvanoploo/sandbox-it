//! Launch-conflict scanning: find and stop instances of a profile's target
//! that are running outside the sandbox.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

use crate::profiles::store::ProfileStore;
use crate::sessions::{process_start_stamp, LaunchConflict, SessionManager};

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

/// A PID may only be signaled (or kept in the wait loop) while its start stamp
/// proves it is still the process we scanned: readable and equal on both sides.
/// Unreadable on either side means identity is unproven — fail closed.
fn stamp_proves_same(captured: Option<&str>, rechecked: Option<&str>) -> bool {
    captured.is_some() && captured == rechecked
}

fn stop_external_instances(app: &AppHandle, id: &str) -> Result<(), String> {
    let profile = ProfileStore::from_default_paths()?.get(id)?;
    let Some(exe) = resolve_target_exe(&profile.target.command) else {
        return Ok(());
    };
    let conflicts = find_external_instances("/proc", &exe, &owned_pids(app));
    // Capture start stamps at scan time and re-check before signaling: a
    // process that exits in between may have its PID reused by an unrelated
    // process, which must never receive our SIGTERM. An unreadable stamp means
    // identity is unproven: fail closed and leave that process alone.
    let stamps: Vec<Option<String>> = conflicts
        .iter()
        .map(|c| process_start_stamp(c.pid))
        .collect();
    let mut signaled: Vec<(u32, String)> = Vec::new();
    for (conflict, stamp) in conflicts.iter().zip(&stamps) {
        let rechecked = process_start_stamp(conflict.pid);
        if !stamp_proves_same(stamp.as_deref(), rechecked.as_deref()) {
            continue;
        }
        if unsafe { libc::kill(conflict.pid as i32, libc::SIGTERM) } != 0 {
            if std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH) {
                continue;
            }
            return Err(format!("could not signal pid {} ({})", conflict.pid, conflict.name));
        }
        signaled.push((conflict.pid, rechecked.expect("stamp_proves_same proved it readable")));
    }
    // Wait only on the PIDs actually signaled, re-verifying each start stamp
    // per pass: a signaled process that exits and has its PID reused within
    // the window must not hold the loop open and fake a timeout.
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        let alive = signaled.iter().any(|(pid, stamp)| {
            let alive = unsafe { libc::kill(*pid as i32, 0) } == 0;
            alive && stamp_proves_same(Some(stamp.as_str()), process_start_stamp(*pid).as_deref())
        });
        if !alive {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    Err(format!(
        "{} did not stop within 3s — close it manually and retry",
        signaled
            .iter()
            .map(|(pid, _)| pid.to_string())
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

    #[test]
    fn stamp_proves_same_fails_closed() {
        // Unreadable at scan time or at re-check: identity unproven, never signal.
        assert!(!stamp_proves_same(None, Some("100")));
        assert!(!stamp_proves_same(Some("100"), None));
        // Both unreadable must not count as "equal" — fail closed.
        assert!(!stamp_proves_same(None, None));
        // PID reused between scan and signal: the stamps differ.
        assert!(!stamp_proves_same(Some("100"), Some("456")));
        // Still the same process: identity proven.
        assert!(stamp_proves_same(Some("100"), Some("100")));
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
    fn test_is_sandboxed_comm_matches_full_paths_and_sandbox_exec() {
        assert!(is_sandboxed_comm("/usr/bin/sandbox-exec"));
        assert!(is_sandboxed_comm("/Applications/Sandbox-It.app/Contents/MacOS/sandbox-it"));
        assert!(is_sandboxed_comm("/path/to/srt-sidecar-universal-apple-darwin"));
        assert!(is_sandboxed_comm("bwrap"));
        assert!(!is_sandboxed_comm("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"));
    }

}
