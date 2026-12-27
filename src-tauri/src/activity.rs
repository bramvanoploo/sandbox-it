use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ActivityOutcome {
    Blocked,
    Allowed,
    Info,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ActivityKind {
    Network,
    Files,
    System,
    Session,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEntry {
    pub id: u64,
    pub profile_id: String,
    pub timestamp: String,
    pub last_seen: String,
    pub count: u32,
    pub outcome: ActivityOutcome,
    pub kind: ActivityKind,
    /// macOS Seatbelt labels read denials as filesystem events too; the
    /// Allow action grants writes only, so the UI hides it for these.
    #[serde(default)]
    pub read_blocked: bool,
    pub target: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    pub raw_line: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PendingAsk {
    pub request_id: String,
    pub profile_id: String,
    pub host: String,
    pub port: u16,
    pub timestamp: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedSidecarEvent {
    Activity(ActivityEntry),
    Ask(PendingAsk),
    Exit {
        code: Option<i32>,
        signal: Option<String>,
    },
    Ignore,
}

pub fn now_iso_timestamp() -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    format_unix_millis_iso(millis)
}

fn format_unix_millis_iso(millis: i64) -> String {
    let secs = millis.div_euclid(1000);
    let ms = millis.rem_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;
    let second = rem % 60;

    // Howard Hinnant civil-from-days algorithm
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };

    format!("{y:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}.{ms:03}Z")
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn parse_iso_millis(ts: &str) -> Option<i64> {
    let s = ts.trim().strip_suffix('Z')?;
    let (date_part, time_part) = s.split_once('T')?;
    let mut d_it = date_part.split('-');
    let y: i64 = d_it.next()?.parse().ok()?;
    let m: i64 = d_it.next()?.parse().ok()?;
    let d: i64 = d_it.next()?.parse().ok()?;

    let (hms, frac) = match time_part.split_once('.') {
        Some((l, r)) => (l, r),
        None => (time_part, "0"),
    };
    let mut t_it = hms.split(':');
    let hh: i64 = t_it.next()?.parse().ok()?;
    let mm: i64 = t_it.next()?.parse().ok()?;
    let ss: i64 = t_it.next()?.parse().ok()?;

    let ms_str: String = frac.chars().take(3).collect();
    let padded = format!("{ms_str:0<3}");
    let ms: i64 = padded.parse().ok()?;

    let days = days_from_civil(y, m, d);
    Some((days * 86_400 + hh * 3600 + mm * 60 + ss) * 1000 + ms)
}

fn format_host_port(host: Option<&str>, port: Option<u64>, fallback: &str) -> String {
    match (host, port.and_then(|p| u16::try_from(p).ok())) {
        (Some(h), Some(p)) => crate::sessions::format_host_port(h, p),
        (Some(h), None) => h.to_string(),
        _ => fallback.to_string(),
    }
}

/// Seatbelt emits lines like `bash(4242) deny(1) file-read-data /path`. Match
/// the operation token immediately after `deny`/`deny(...)` so a blocked write
/// whose path happens to contain `"file-read"` is never misclassified.
fn is_seatbelt_read_denial(raw_line: &str) -> bool {
    let mut tokens = raw_line.split_whitespace();
    while let Some(tok) = tokens.next() {
        if tok == "deny" || tok.starts_with("deny(") {
            if let Some(op) = tokens.next() {
                if op.starts_with("file-read") {
                    return true;
                }
            }
        }
    }
    false
}

pub fn parse_sidecar_event(profile_id: &str, line: &str) -> ParsedSidecarEvent {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return ParsedSidecarEvent::Ignore;
    }

    let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) else {
        return ParsedSidecarEvent::Ignore;
    };
    let Some(obj) = val.as_object() else {
        return ParsedSidecarEvent::Ignore;
    };
    let Some(ev_type) = obj.get("type").and_then(|v| v.as_str()) else {
        return ParsedSidecarEvent::Ignore;
    };

    let timestamp = obj
        .get("timestamp")
        .and_then(|v| v.as_str())
        .map(ToString::to_string)
        .unwrap_or_else(now_iso_timestamp);

    match ev_type {
        "violation" => {
            let raw_kind = obj.get("kind").and_then(|v| v.as_str());
            let kind = match raw_kind {
                Some("network") => ActivityKind::Network,
                Some("filesystem") => ActivityKind::Files,
                _ => ActivityKind::System,
            };
            let raw_line = obj
                .get("line")
                .and_then(|v| v.as_str())
                .unwrap_or(trimmed)
                .to_string();
            let target = match kind {
                ActivityKind::Network => format_host_port(
                    obj.get("host").and_then(|v| v.as_str()),
                    obj.get("port").and_then(|v| v.as_u64()),
                    &raw_line,
                ),
                ActivityKind::Files => obj
                    .get("path")
                    .and_then(|v| v.as_str())
                    .map(ToString::to_string)
                    .unwrap_or_else(|| raw_line.clone()),
                _ => obj
                    .get("path")
                    .and_then(|v| v.as_str())
                    .map(ToString::to_string)
                    .unwrap_or_else(|| raw_line.clone()),
            };
            let reason = obj
                .get("reason")
                .and_then(|v| v.as_str())
                .map(ToString::to_string);
            let op_is_read = obj
                .get("operation")
                .and_then(|v| v.as_str())
                .is_some_and(|op| op.starts_with("file-read"));
            let read_blocked =
                kind == ActivityKind::Files && (op_is_read || is_seatbelt_read_denial(&raw_line));

            ParsedSidecarEvent::Activity(ActivityEntry {
                id: 0,
                profile_id: profile_id.to_string(),
                timestamp: timestamp.clone(),
                last_seen: timestamp,
                count: 1,
                outcome: ActivityOutcome::Blocked,
                kind,
                target,
                reason,
                rule: None,
                raw_line,
                read_blocked,
            })
        }
        "network_allowed" => {
            let host = obj.get("host").and_then(|v| v.as_str());
            let port = obj.get("port").and_then(|v| v.as_u64());
            let target = format_host_port(host, port, "network");
            let rule = obj
                .get("rule")
                .and_then(|v| v.as_str())
                .map(ToString::to_string);
            let reason = obj
                .get("source")
                .and_then(|v| v.as_str())
                .map(ToString::to_string);

            ParsedSidecarEvent::Activity(ActivityEntry {
                id: 0,
                profile_id: profile_id.to_string(),
                timestamp: timestamp.clone(),
                last_seen: timestamp,
                count: 1,
                outcome: ActivityOutcome::Allowed,
                kind: ActivityKind::Network,
                read_blocked: false,
                target,
                reason,
                rule,
                raw_line: trimmed.to_string(),
            })
        }
        "ask_network" => {
            let Some(request_id) = obj.get("requestId").and_then(|v| v.as_str()) else {
                return ParsedSidecarEvent::Ignore;
            };
            let Some(host) = obj.get("host").and_then(|v| v.as_str()) else {
                return ParsedSidecarEvent::Ignore;
            };
            let port = obj
                .get("port")
                .and_then(|v| v.as_u64())
                .and_then(|p| u16::try_from(p).ok())
                .unwrap_or(0);

            ParsedSidecarEvent::Ask(PendingAsk {
                request_id: request_id.to_string(),
                profile_id: profile_id.to_string(),
                host: host.to_string(),
                port,
                timestamp,
            })
        }
        "ready" => {
            let pid = obj.get("pid").and_then(|v| v.as_u64());
            let warnings = obj
                .get("warnings")
                .and_then(|v| v.as_array())
                .map(|a| a.len())
                .unwrap_or(0);
            let target = match pid {
                Some(p) => format!("Sandbox ready (PID {p})"),
                None => "Sandbox ready".to_string(),
            };
            let reason = if warnings > 0 {
                Some(format!("{warnings} capability warning(s)"))
            } else {
                None
            };

            ParsedSidecarEvent::Activity(ActivityEntry {
                id: 0,
                profile_id: profile_id.to_string(),
                timestamp: timestamp.clone(),
                last_seen: timestamp,
                count: 1,
                outcome: ActivityOutcome::Info,
                kind: ActivityKind::Session,
                read_blocked: false,
                target,
                reason,
                rule: None,
                raw_line: trimmed.to_string(),
            })
        }
        "config_updated" => ParsedSidecarEvent::Activity(ActivityEntry {
            id: 0,
            profile_id: profile_id.to_string(),
            timestamp: timestamp.clone(),
            last_seen: timestamp,
            count: 1,
            outcome: ActivityOutcome::Allowed,
            kind: ActivityKind::Session,
            read_blocked: false,
            target: "Rules updated live".to_string(),
            reason: None,
            rule: None,
            raw_line: trimmed.to_string(),
        }),
        "config_error" => {
            let message = obj
                .get("message")
                .and_then(|v| v.as_str())
                .map(ToString::to_string);
            ParsedSidecarEvent::Activity(ActivityEntry {
                id: 0,
                profile_id: profile_id.to_string(),
                timestamp: timestamp.clone(),
                last_seen: timestamp,
                count: 1,
                outcome: ActivityOutcome::Blocked,
                kind: ActivityKind::Session,
                read_blocked: false,
                target: "Config update failed".to_string(),
                reason: message,
                rule: None,
                raw_line: trimmed.to_string(),
            })
        }
        "exit" => {
            let code = obj
                .get("code")
                .and_then(|v| v.as_i64())
                .and_then(|c| i32::try_from(c).ok());
            let signal = obj
                .get("signal")
                .and_then(|v| v.as_str())
                .map(ToString::to_string);
            ParsedSidecarEvent::Exit { code, signal }
        }
        _ => ParsedSidecarEvent::Ignore,
    }
}

#[derive(Debug)]
pub struct ActivityStore {
    max_entries: usize,
    coalesce_window_ms: i64,
    next_id: u64,
    entries: HashMap<String, VecDeque<ActivityEntry>>,
}

impl Default for ActivityStore {
    fn default() -> Self {
        Self::new(1000, 5000)
    }
}

impl ActivityStore {
    pub fn new(max_entries: usize, coalesce_window_ms: i64) -> Self {
        Self {
            max_entries: max_entries.max(1),
            coalesce_window_ms,
            next_id: 1,
            entries: HashMap::new(),
        }
    }

    pub fn push(&mut self, mut entry: ActivityEntry) -> ActivityEntry {
        let queue = self.entries.entry(entry.profile_id.clone()).or_default();

        if self.coalesce_window_ms > 0 {
            if let Some(last) = queue.back_mut() {
                let same_signature = last.outcome == entry.outcome
                    && last.kind == entry.kind
                    && last.target == entry.target
                    && last.reason == entry.reason
                    && last.read_blocked == entry.read_blocked;
                if same_signature {
                    let within_window = match (
                        parse_iso_millis(&last.last_seen),
                        parse_iso_millis(&entry.timestamp),
                    ) {
                        (Some(prev_ms), Some(cur_ms)) => {
                            (cur_ms - prev_ms).abs() <= self.coalesce_window_ms
                        }
                        _ => false,
                    };
                    if within_window {
                        last.count = last.count.saturating_add(entry.count.max(1));
                        last.last_seen = entry.last_seen;
                        return last.clone();
                    }
                }
            }
        }

        entry.id = self.next_id;
        self.next_id += 1;
        queue.push_back(entry.clone());

        while queue.len() > self.max_entries {
            queue.pop_front();
        }

        entry
    }

    pub fn list(&self, profile_id: &str) -> Vec<ActivityEntry> {
        self.entries
            .get(profile_id)
            .map(|q| q.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub fn blocked_count(&self, profile_id: &str) -> usize {
        self.entries
            .get(profile_id)
            .map(|q| {
                q.iter()
                    .filter(|e| e.outcome == ActivityOutcome::Blocked)
                    .map(|e| e.count as usize)
                    .sum()
            })
            .unwrap_or(0)
    }

    /// (allowed, blocked) sums of `count` across all kinds — matches the
    /// Activity tab badge, which reduces entry counts by outcome.
    pub fn outcome_sums(&self, profile_id: &str) -> (usize, usize) {
        self.entries
            .get(profile_id)
            .map(|q| {
                let mut allowed = 0;
                let mut blocked = 0;
                for e in q.iter() {
                    match e.outcome {
                        ActivityOutcome::Allowed => allowed += e.count as usize,
                        ActivityOutcome::Blocked => blocked += e.count as usize,
                        ActivityOutcome::Info => {}
                    }
                }
                (allowed, blocked)
            })
            .unwrap_or((0, 0))
    }

    pub fn clear(&mut self, profile_id: &str) {
        self.entries.remove(profile_id);
    }
}

struct OpenLog {
    path: PathBuf,
    writer: BufWriter<File>,
    bytes_written: u64,
}

/// Keeps one buffered log file handle open per profile and tracks written bytes
/// in memory so bursts avoid per-event `create_dir_all` + `metadata` + `open`.
#[derive(Default)]
pub struct RotatedLogWriter {
    files: HashMap<String, OpenLog>,
}

fn rotate_log_file(path: &Path) -> Result<(), String> {
    let rotated = PathBuf::from(format!("{}.1", path.display()));
    let _ = fs::remove_file(&rotated);
    fs::rename(path, &rotated)
        .map_err(|err| format!("Failed rotating log {}: {err}", path.display()))
}

impl RotatedLogWriter {
    pub fn append(
        &mut self,
        profile_id: &str,
        path: &Path,
        entry: &ActivityEntry,
        max_bytes: u64,
    ) -> Result<(), String> {
        let mut line = serde_json::to_vec(entry)
            .map_err(|err| format!("Failed serializing activity entry: {err}"))?;
        line.push(b'\n');

        let needs_reopen = self
            .files
            .get(profile_id)
            .map(|log| log.path != path || log.bytes_written >= max_bytes)
            .unwrap_or(true);

        if needs_reopen {
            if let Some(mut old) = self.files.remove(profile_id) {
                let _ = old.writer.flush();
                if old.path == path && old.bytes_written >= max_bytes {
                    rotate_log_file(path)?;
                }
            }
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|err| format!("Failed to create {}: {err}", parent.display()))?;
            }
            let existing_len = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
            let bytes_written = if existing_len >= max_bytes {
                rotate_log_file(path)?;
                0
            } else {
                existing_len
            };
            let file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .map_err(|err| format!("Failed opening {}: {err}", path.display()))?;
            self.files.insert(
                profile_id.to_string(),
                OpenLog {
                    path: path.to_path_buf(),
                    writer: BufWriter::new(file),
                    bytes_written,
                },
            );
        }

        let log = self.files.get_mut(profile_id).expect("log writer just inserted");
        log.writer
            .write_all(&line)
            .map_err(|err| format!("Failed writing {}: {err}", path.display()))?;
        log.bytes_written = log.bytes_written.saturating_add(line.len() as u64);
        Ok(())
    }

    pub fn flush_all(&mut self) {
        for log in self.files.values_mut() {
            let _ = log.writer.flush();
        }
    }

    pub fn remove(&mut self, profile_id: &str) {
        if let Some(mut log) = self.files.remove(profile_id) {
            let _ = log.writer.flush();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn test_parse_sidecar_events_violation_allowed_ask_and_lifecycle() {
        let net_block = r#"{"type":"violation","kind":"network","host":"evil.example","port":443,"reason":"allowlist","line":"blocked evil.example:443","timestamp":"2026-12-17T00:00:00.000Z"}"#;
        match parse_sidecar_event("app1", net_block) {
            ParsedSidecarEvent::Activity(e) => {
                assert_eq!(e.outcome, ActivityOutcome::Blocked);
                assert_eq!(e.kind, ActivityKind::Network);
                assert_eq!(e.target, "evil.example:443");
                assert_eq!(e.reason.as_deref(), Some("allowlist"));
            }
            other => panic!("unexpected: {other:?}"),
        }

        let fs_block = r#"{"type":"violation","kind":"filesystem","path":"/home/user/.ssh/id_rsa","line":"read denied","timestamp":"2026-12-17T00:00:01.000Z"}"#;
        match parse_sidecar_event("app1", fs_block) {
            ParsedSidecarEvent::Activity(e) => {
                assert_eq!(e.outcome, ActivityOutcome::Blocked);
                assert_eq!(e.kind, ActivityKind::Files);
                assert_eq!(e.target, "/home/user/.ssh/id_rsa");
                assert!(!e.read_blocked, "Linux write-monitor events are not read denials");
            }
            other => panic!("unexpected: {other:?}"),
        }

        let fs_read = r#"{"type":"violation","kind":"filesystem","path":"/home/user/.ssh/id_rsa","line":"bash(4242) deny(1) file-read-data /home/user/.ssh/id_rsa","timestamp":"2026-12-17T00:00:01.500Z"}"#;
        match parse_sidecar_event("app1", fs_read) {
            ParsedSidecarEvent::Activity(e) => {
                assert!(e.read_blocked, "macOS file-read denial must be flagged read-only");
            }
            other => panic!("unexpected: {other:?}"),
        }

        let fs_write_with_read_in_path = r#"{"type":"violation","kind":"filesystem","path":"/tmp/file-read-test.log","line":"write denied /tmp/file-read-test.log","timestamp":"2026-12-17T00:00:01.700Z"}"#;
        match parse_sidecar_event("app1", fs_write_with_read_in_path) {
            ParsedSidecarEvent::Activity(e) => {
                assert!(
                    !e.read_blocked,
                    "write denial whose path contains 'file-read' must not be flagged read-only"
                );
            }
            other => panic!("unexpected: {other:?}"),
        }

        let allowed = r#"{"type":"network_allowed","host":"api.openai.com","port":443,"source":"allowlist","rule":"api.openai.com:443","timestamp":"2026-12-17T00:00:02.000Z"}"#;
        match parse_sidecar_event("app1", allowed) {
            ParsedSidecarEvent::Activity(e) => {
                assert_eq!(e.outcome, ActivityOutcome::Allowed);
                assert_eq!(e.kind, ActivityKind::Network);
                assert_eq!(e.target, "api.openai.com:443");
                assert_eq!(e.rule.as_deref(), Some("api.openai.com:443"));
            }
            other => panic!("unexpected: {other:?}"),
        }

        let ask = r#"{"type":"ask_network","requestId":"req-123","host":"crates.io","port":443,"timestamp":"2026-12-17T00:00:03.000Z"}"#;
        match parse_sidecar_event("app1", ask) {
            ParsedSidecarEvent::Ask(a) => {
                assert_eq!(a.request_id, "req-123");
                assert_eq!(a.host, "crates.io");
                assert_eq!(a.port, 443);
            }
            other => panic!("unexpected: {other:?}"),
        }

        let exit = r#"{"type":"exit","code":0,"signal":null}"#;
        assert_eq!(
            parse_sidecar_event("app1", exit),
            ParsedSidecarEvent::Exit {
                code: Some(0),
                signal: None
            }
        );
    }

    #[test]
    fn test_activity_store_coalesces_bursts_within_window() {
        let mut store = ActivityStore::new(100, 5000);
        let mk = |ts: &str| ActivityEntry {
            id: 0,
            profile_id: "app1".to_string(),
            timestamp: ts.to_string(),
            last_seen: ts.to_string(),
            count: 1,
            outcome: ActivityOutcome::Blocked,
            kind: ActivityKind::Network,
            read_blocked: false,
            target: "telemetry.example:443".to_string(),
            reason: Some("allowlist".to_string()),
            rule: None,
            raw_line: "line".to_string(),
        };

        store.push(mk("2026-12-17T00:00:00.000Z"));
        store.push(mk("2026-12-17T00:00:02.500Z"));
        let list = store.list("app1");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].count, 2);
        assert_eq!(list[0].last_seen, "2026-12-17T00:00:02.500Z");

        // Outside 5000ms window creates a new entry
        store.push(mk("2026-12-17T00:00:10.000Z"));
        assert_eq!(store.list("app1").len(), 2);
    }

    #[test]
    fn test_activity_store_does_not_coalesce_read_and_write_denials() {
        let mut store = ActivityStore::new(100, 5000);
        let mk = |ts: &str, read_blocked: bool| ActivityEntry {
            id: 0,
            profile_id: "app1".to_string(),
            timestamp: ts.to_string(),
            last_seen: ts.to_string(),
            count: 1,
            outcome: ActivityOutcome::Blocked,
            kind: ActivityKind::Files,
            read_blocked,
            target: "/Users/u/.ssh/id_rsa".to_string(),
            reason: None,
            rule: None,
            raw_line: "line".to_string(),
        };

        store.push(mk("2026-12-17T00:00:00.000Z", true));
        store.push(mk("2026-12-17T00:00:01.000Z", false));
        let list = store.list("app1");
        assert_eq!(list.len(), 2, "read and write denials must stay distinct");
        assert!(list[0].read_blocked);
        assert!(!list[1].read_blocked);
    }

    #[test]
    fn test_outcome_sums_count_all_kind_entries() {
        let mut store = ActivityStore::new(100, 5000);
        let mk = |outcome: ActivityOutcome, kind: ActivityKind, target: &str, count: u32| {
            ActivityEntry {
                id: 0,
                profile_id: "app1".to_string(),
                timestamp: "2026-12-17T00:00:00.000Z".to_string(),
                last_seen: "2026-12-17T00:00:00.000Z".to_string(),
                count,
                outcome,
                kind,
                read_blocked: false,
                target: target.to_string(),
                reason: None,
                rule: None,
                raw_line: "line".to_string(),
            }
        };

        store.push(mk(
            ActivityOutcome::Allowed,
            ActivityKind::Network,
            "api.openai.com:443",
            2,
        ));
        store.push(mk(
            ActivityOutcome::Blocked,
            ActivityKind::Network,
            "evil.example:443",
            1,
        ));
        store.push(mk(
            ActivityOutcome::Blocked,
            ActivityKind::Files,
            "/etc/hosts",
            5,
        ));
        store.push(mk(
            ActivityOutcome::Info,
            ActivityKind::Session,
            "Launched",
            1,
        ));

        // Sums of `count`, not rows, and every kind — matching the Activity
        // tab badge (which reduces entry counts by outcome).
        assert_eq!(store.outcome_sums("app1"), (2, 6));
    }

    #[test]
    fn test_activity_store_evicts_oldest_beyond_capacity() {
        let mut store = ActivityStore::new(3, 0);
        for i in 0..5 {
            store.push(ActivityEntry {
                id: 0,
                profile_id: "app1".to_string(),
                timestamp: format!("2026-12-17T00:00:0{i}.000Z"),
                last_seen: format!("2026-12-17T00:00:0{i}.000Z"),
                count: 1,
                outcome: ActivityOutcome::Allowed,
                kind: ActivityKind::Network,
                read_blocked: false,
                target: format!("host{i}.example:443"),
                reason: None,
                rule: None,
                raw_line: "line".to_string(),
            });
        }
        let list = store.list("app1");
        assert_eq!(list.len(), 3);
        let targets: Vec<_> = list.iter().map(|e| e.target.as_str()).collect();
        assert_eq!(
            targets,
            vec!["host2.example:443", "host3.example:443", "host4.example:443"]
        );
    }

    #[test]
    fn test_rotated_log_writer_buffers_and_rotates() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("sandbox-it-buflog-{unique}"));
        fs::create_dir_all(&dir).unwrap();
        let log_path: PathBuf = dir.join("app1.jsonl");
        let mut writer = RotatedLogWriter::default();

        for i in 0..10 {
            let entry = ActivityEntry {
                id: i,
                profile_id: "app1".to_string(),
                timestamp: "2026-12-17T00:00:00.000Z".to_string(),
                last_seen: "2026-12-17T00:00:00.000Z".to_string(),
                count: 1,
                outcome: ActivityOutcome::Blocked,
                kind: ActivityKind::Network,
                read_blocked: false,
                target: format!("blocked-{i}.example:443"),
                reason: Some("allowlist".to_string()),
                rule: None,
                raw_line: "raw".to_string(),
            };
            writer
                .append("app1", &log_path, &entry, 400)
                .expect("buffered append should succeed");
        }
        writer.flush_all();
        writer.remove("app1");

        let rotated = PathBuf::from(format!("{}.1", log_path.display()));
        assert!(log_path.is_file());
        assert!(rotated.is_file());
        assert!(fs::metadata(&log_path).unwrap().len() <= 800);

        let _ = fs::remove_dir_all(&dir);
    }
}
