use serde::Serialize;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProbeResult {
    pub reachable: bool,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanHit {
    pub port: u16,
    pub reachable: bool,
}

fn connect(host: &str, port: u16) -> Option<TcpStream> {
    // Strip any existing brackets before formatting so `[::1]` isn't double-bracketed.
    let bare = host.trim().trim_start_matches('[').trim_end_matches(']');
    let target = if bare.contains(':') {
        format!("[{bare}]:{port}")
    } else {
        format!("{bare}:{port}")
    };
    let addrs = target.to_socket_addrs().ok()?;
    for addr in addrs {
        if let Ok(stream) = TcpStream::connect_timeout(&addr, Duration::from_secs(1)) {
            return Some(stream);
        }
    }
    None
}

fn http_get(host: &str, port: u16, path: &str) -> Option<(u16, String)> {
    let bare = host.trim().trim_start_matches('[').trim_end_matches(']');
    let host_header = if bare.contains(':') {
        format!("[{bare}]:{port}")
    } else {
        format!("{bare}:{port}")
    };
    let mut stream = connect(bare, port)?;
    stream.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: {host_header}\r\nAccept: application/json\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(request.as_bytes()).ok()?;
    // Cap the response so a hostile drip can't hold the worker forever.
    let mut limited = stream.take(1024 * 1024);
    let mut raw = String::new();
    limited.read_to_string(&mut raw).ok()?;
    let (head, body) = raw.split_once("\r\n\r\n")?;
    let status = head.split_whitespace().nth(1)?.parse().ok()?;
    Some((status, body.to_string()))
}

fn model_count(body: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(body).ok()?;
    let count = value.get("data")?.as_array()?.len();
    Some(if count == 1 { "1 model".to_string() } else { format!("{count} models") })
}

pub fn probe(host: &str, port: u16) -> ProbeResult {
    if let Some((status, body)) = http_get(host, port, "/v1/models") {
        if (200..300).contains(&status) {
            return ProbeResult { reachable: true, detail: model_count(&body) };
        }
    }
    if let Some((status, _)) = http_get(host, port, "/health") {
        if (200..300).contains(&status) {
            return ProbeResult { reachable: true, detail: None };
        }
    }
    ProbeResult { reachable: false, detail: None }
}

pub fn scan(host: &str, ports: &[u16]) -> Vec<ScanHit> {
    std::thread::scope(|scope| {
        let handles: Vec<_> = ports
            .iter()
            .map(|port| {
                let port = *port;
                scope.spawn(move || ScanHit { port, reachable: probe(host, port).reachable })
            })
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok()).collect()
    })
}

const SERVER_BINARIES: &[(&str, &[&str])] = &[
    ("strata", &["strata"]),
    ("ollama", &["ollama"]),
    ("lmstudio", &["lms"]),
    ("llama.cpp", &["llama-server"]),
    ("vllm", &["vllm"]),
    ("sglang", &["sglang"]),
    ("jan", &["jan"]),
    ("gpt4all", &["gpt4all"]),
    ("splash", &["splash"]),
    ("tabbyapi", &["tabby-api"]),
    ("koboldcpp", &["koboldcpp"]),
    ("localai", &["local-ai"]),
    ("tgi", &["text-generation-launcher"]),
    ("mlx", &["mlx_lm.server"]),
];

fn command_exists(name: &str) -> bool {
    crate::paths::effective_path_dirs()
        .into_iter()
        .any(|dir| dir.join(name).exists())
}

pub fn installed(server_id: &str) -> bool {
    if SERVER_BINARIES.iter().any(|(id, bins)| *id == server_id && bins.iter().any(|b| command_exists(b))) {
        return true;
    }
    #[cfg(target_os = "macos")]
    {
        let mut dirs = vec![std::path::PathBuf::from("/Applications")];
        if let Some(home) = dirs::home_dir() {
            dirs.push(home.join("Applications"));
        }
        return installed_in_app_dirs(server_id, &dirs);
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

/// App bundles that mark a server as installed, checked in the given directories
/// (macOS: /Applications and ~/Applications).
#[cfg(any(target_os = "macos", test))]
fn installed_in_app_dirs(server_id: &str, app_dirs: &[std::path::PathBuf]) -> bool {
    const APPS: &[(&str, &str)] = &[
        ("lmstudio", "LM Studio.app"),
        ("jan", "Jan.app"),
        ("gpt4all", "GPT4All.app"),
        ("splash", "Splash.app"),
    ];
    APPS.iter().any(|(id, app)| {
        *id == server_id && app_dirs.iter().any(|dir| dir.join(app).exists())
    })
}

#[tauri::command]
pub async fn inference_probe_server(host: String, port: u16) -> Result<ProbeResult, String> {
    tauri::async_runtime::spawn_blocking(move || probe(&host, port))
        .await
        .map_err(|err| err.to_string())
}

#[tauri::command]
pub async fn inference_scan_ports(host: String, ports: Vec<u16>) -> Result<Vec<ScanHit>, String> {
    // Trust boundary: dedupe and cap so a caller can't fan out unbounded threads.
    let unique: Vec<u16> = ports
        .into_iter()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .take(64)
        .collect();
    tauri::async_runtime::spawn_blocking(move || scan(&host, &unique))
        .await
        .map_err(|err| err.to_string())
}

#[tauri::command]
pub async fn inference_is_server_installed(server_id: String) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || installed(&server_id))
        .await
        .map_err(|err| err.to_string())
}

#[cfg(test)]
mod tests {
    use super::{installed, installed_in_app_dirs, probe};
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    fn serve_once(response: &'static [u8]) -> u16 {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                // Read the request like a real server; closing with unread
                // bytes makes the kernel RST and drops the response.
                let mut buf = [0u8; 1024];
                let _ = stream.read(&mut buf);
                let _ = stream.write_all(response);
                let _ = stream.flush();
            }
        });
        port
    }

    #[test]
    fn probe_reports_reachable_for_http_json_server() {
        let port = serve_once(
            b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{\"data\":[{\"id\":\"m\"}]}",
        );
        let result = probe("127.0.0.1", port);
        assert!(result.reachable);
        assert_eq!(result.detail.as_deref(), Some("1 model"));
    }

    #[test]
    fn probe_reports_unreachable_for_non_http_listener() {
        let port = serve_once(b"\x00\x01\x02 not http at all");
        assert!(!probe("127.0.0.1", port).reachable);
    }

    #[test]
    fn probe_reports_unreachable_for_closed_port() {
        let port = {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            listener.local_addr().unwrap().port()
        };
        assert!(!probe("127.0.0.1", port).reachable);
    }

    #[test]
    fn probe_handles_bare_ipv6_loopback_host() {
        let listener = TcpListener::bind("[::1]:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0u8; 1024];
                let _ = stream.read(&mut buf);
                let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            }
        });
        assert!(probe("::1", port).reachable);
    }

    #[test]
    fn installed_unknown_server_is_false() {
        assert!(!installed("nope"));
    }

    /// Removes temp dirs even when a test panics mid-assertion.
    struct TempAppDirs(Vec<std::path::PathBuf>);
    impl Drop for TempAppDirs {
        fn drop(&mut self) {
            for dir in &self.0 {
                let _ = std::fs::remove_dir_all(dir);
            }
        }
    }

    #[test]
    fn installed_app_bundles_checked_in_given_dirs() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sandbox-it-infer-{unique}"));
        let empty = std::env::temp_dir().join(format!("sandbox-it-infer-empty-{unique}"));
        std::fs::create_dir_all(root.join("LM Studio.app")).unwrap();
        std::fs::create_dir_all(&empty).unwrap();
        let _guard = TempAppDirs(vec![root.clone(), empty.clone()]);

        assert!(installed_in_app_dirs("lmstudio", &[root.clone()]));
        assert!(!installed_in_app_dirs("lmstudio", &[empty.clone()]));
        assert!(!installed_in_app_dirs("ollama", &[root.clone()]));
    }
}