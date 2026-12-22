//! Process-tree helpers: who is a descendant of whom, on Linux (`/proc`) and
//! macOS (`ps`). Shared by the single-instance guard, the launch-conflict scan,
//! and the tray's owned-process accounting. Detection policy lives nowhere here.

use std::collections::{HashMap, HashSet};

#[cfg(not(target_os = "macos"))]
use std::fs;

#[cfg(target_os = "macos")]
use std::process::Command;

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

#[cfg(target_os = "linux")]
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

#[cfg(not(target_os = "macos"))]
pub(crate) fn comm_of(proc_root: &str, pid: u32) -> String {
    fs::read_to_string(format!("{proc_root}/{pid}/comm"))
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// Parse one `ps -axo pid=,ppid=,comm=` line keeping spaces in `comm` (macOS emits
/// full executable paths such as `/Applications/Google Chrome.app/Contents/MacOS/Google Chrome`).
#[cfg(any(target_os = "macos", test))]
pub(crate) fn parse_ps_pid_ppid_comm(line: &str) -> Option<(u32, u32, String)> {
    let trimmed = line.trim_start();
    let (pid_str, rest) = trimmed.split_once(char::is_whitespace)?;
    let pid = pid_str.parse::<u32>().ok()?;
    let rest = rest.trim_start();
    let (ppid_str, comm_raw) = rest.split_once(char::is_whitespace)?;
    let ppid = ppid_str.parse::<u32>().ok()?;
    let comm = comm_raw.trim();
    if comm.is_empty() {
        return None;
    }
    Some((pid, ppid, comm.to_string()))
}

/// One `ps` pass serving the owned-pids scan and conflict scan on macOS.
#[cfg(target_os = "macos")]
pub(crate) fn ps_process_table() -> Vec<(u32, u32, String)> {
    let Ok(out) = Command::new("ps").args(["-axo", "pid=,ppid=,comm="]).output() else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(parse_ps_pid_ppid_comm)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn test_parse_ps_pid_ppid_comm_preserves_spaces_in_paths() {
        assert_eq!(
            parse_ps_pid_ppid_comm(
                "  1234     1 /Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
            ),
            Some((
                1234,
                1,
                "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome".to_string()
            ))
        );
        assert_eq!(
            parse_ps_pid_ppid_comm("42 1 /usr/bin/sandbox-exec"),
            Some((42, 1, "/usr/bin/sandbox-exec".to_string()))
        );
        assert_eq!(parse_ps_pid_ppid_comm("bad line"), None);
    }
}