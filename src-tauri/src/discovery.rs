use serde::Serialize;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use tauri::Emitter;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredApp {
    pub id: String,
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub icon: Option<String>,
    pub terminal: bool,
    pub desktop_file: String,
    pub categories: Vec<String>,
    pub keywords: Vec<String>,
    pub mime_types: Vec<String>,
    pub comment: Option<String>,
    /// True when AMFI kills the app at exec under sandbox-it's launch path
    /// (Apple system apps carry trust-cache launch constraints). Certain block.
    pub macos_launch_blocked: bool,
    /// Advisory note about launch constraints, shown in the app picker. Set for
    /// embedded constraints too (those only *may* block — e.g. Safari launches
    /// fine despite a volume-based self constraint).
    pub macos_launch_note: Option<String>,
}

fn is_field_code(token: &str) -> bool {
    matches!(
        token,
        "%u" | "%U"
            | "%f"
            | "%F"
            | "%d"
            | "%D"
            | "%n"
            | "%N"
            | "%i"
            | "%c"
            | "%k"
            | "%v"
            | "%m"
    )
}

fn tokenize_exec(exec_line: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;
    let mut had_token = false;

    for ch in exec_line.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
            had_token = true;
            continue;
        }
        if in_single {
            if ch == '\'' {
                in_single = false;
            } else {
                current.push(ch);
            }
            had_token = true;
            continue;
        }
        if in_double {
            match ch {
                '\\' => escaped = true,
                '"' => in_double = false,
                _ => current.push(ch),
            }
            had_token = true;
            continue;
        }

        match ch {
            '\\' => {
                escaped = true;
                had_token = true;
            }
            '\'' => {
                in_single = true;
                had_token = true;
            }
            '"' => {
                in_double = true;
                had_token = true;
            }
            c if c.is_whitespace() => {
                if had_token {
                    tokens.push(std::mem::take(&mut current));
                    had_token = false;
                }
            }
            c => {
                current.push(c);
                had_token = true;
            }
        }
    }

    if had_token {
        tokens.push(current);
    }

    tokens
}

pub fn parse_desktop_entry(content: &str, path: &Path) -> Option<DiscoveredApp> {
    let file_stem = path.file_stem()?.to_str()?;
    if file_stem.starts_with("sandbox-it-") {
        return None;
    }

    let mut in_main_section = false;
    let mut entry_type: Option<String> = None;
    let mut name: Option<String> = None;
    let mut exec_raw: Option<String> = None;
    let mut icon: Option<String> = None;
    let mut comment: Option<String> = None;
    let mut terminal = false;
    let mut hidden = false;
    let mut no_display = false;
    let mut categories: Vec<String> = Vec::new();
    let mut keywords: Vec<String> = Vec::new();
    let mut mime_types: Vec<String> = Vec::new();

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            if line == "[Desktop Entry]" {
                in_main_section = true;
                continue;
            } else if in_main_section {
                break;
            } else {
                continue;
            }
        }
        if !in_main_section {
            continue;
        }

        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let val = val.trim();

        match key {
            "Type" => entry_type = Some(val.to_string()),
            "Name" if name.is_none() => {
                if !val.is_empty() {
                    name = Some(val.to_string());
                }
            }
            "Exec" => {
                if !val.is_empty() {
                    exec_raw = Some(val.to_string());
                }
            }
            "Icon" => {
                if !val.is_empty() {
                    icon = Some(val.to_string());
                }
            }
            "Comment" if comment.is_none() => {
                if !val.is_empty() {
                    comment = Some(val.to_string());
                }
            }
            "Terminal" => terminal = val.eq_ignore_ascii_case("true"),
            "Hidden" => hidden = val.eq_ignore_ascii_case("true"),
            "NoDisplay" => no_display = val.eq_ignore_ascii_case("true"),
            "Categories" => {
                categories = val
                    .split(';')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToString::to_string)
                    .collect();
            }
            "Keywords" if keywords.is_empty() => {
                keywords = val
                    .split(';')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToString::to_string)
                    .collect();
            }
            "MimeType" => {
                mime_types = val
                    .split(';')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToString::to_string)
                    .collect();
            }
            _ => {}
        }
    }

    if hidden || no_display || entry_type.as_deref() != Some("Application") {
        return None;
    }

    let name = name?;
    let exec_tokens: Vec<String> = tokenize_exec(&exec_raw?)
        .into_iter()
        .filter(|tok| !is_field_code(tok))
        .collect();
    let command = exec_tokens.first()?.clone();
    if command.is_empty() {
        return None;
    }
    let args = exec_tokens.into_iter().skip(1).collect();

    Some(DiscoveredApp {
        id: file_stem.to_string(),
        name,
        command,
        args,
        icon,
        terminal,
        desktop_file: path.display().to_string(),
        categories,
        keywords,
        mime_types,
        comment,
        macos_launch_blocked: false,
        macos_launch_note: None,
    })
}

pub fn scan_desktop_dirs(dirs: &[PathBuf]) -> Vec<DiscoveredApp> {
    scan_desktop_dirs_with_progress(dirs, |_, _| {})
}

const PROGRESS_STRIDE: usize = 8;

pub fn scan_desktop_dirs_with_progress(
    dirs: &[PathBuf],
    mut on_progress: impl FnMut(usize, usize),
) -> Vec<DiscoveredApp> {
    let total = dirs
        .iter()
        .filter_map(|dir| fs::read_dir(dir).ok())
        .flatten()
        .filter(|entry| {
            entry
                .as_ref()
                .map(|e| e.path().extension().and_then(|x| x.to_str()) == Some("desktop"))
                .unwrap_or(false)
        })
        .count();

    let mut seen_ids = HashSet::new();
    let mut apps = Vec::new();
    let mut done = 0;

    for dir in dirs {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        let mut paths: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("desktop"))
            .collect();
        paths.sort();

        for path in paths {
            done += 1;
            if done % PROGRESS_STRIDE == 0 || done == total {
                on_progress(done, total);
            }
            let Ok(content) = fs::read_to_string(&path) else {
                continue;
            };
            if let Some(app) = parse_desktop_entry(&content, &path) {
                if seen_ids.insert(app.id.clone()) {
                    apps.push(app);
                }
            }
        }
    }

    apps.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    });
    apps
}

pub fn default_desktop_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    if let Some(data_dir) = dirs::data_local_dir() {
        dirs.push(data_dir.join("applications"));
        dirs.push(data_dir.join("flatpak/exports/share/applications"));
    }

    dirs.push(PathBuf::from("/usr/local/share/applications"));
    dirs.push(PathBuf::from("/usr/share/applications"));
    dirs.push(PathBuf::from("/var/lib/flatpak/exports/share/applications"));
    dirs.push(PathBuf::from("/var/lib/snapd/desktop/applications"));
    dirs
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        (meta.permissions().mode() & 0o111) != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

pub fn complete_command_path(
    input: &str,
    path_env: Option<&str>,
    home_dir: Option<&Path>,
    limit: usize,
) -> Vec<String> {
    let trimmed = input.trim_start();
    if trimmed.is_empty() || limit == 0 {
        return vec![];
    }

    if trimmed.contains('/') || trimmed.starts_with('~') || trimmed.starts_with('.') {
        let (dir_display, file_prefix) = match trimmed.rfind('/') {
            Some(idx) => (&trimmed[..=idx], &trimmed[idx + 1..]),
            None => ("", trimmed),
        };

        let resolved_dir: PathBuf = if dir_display.is_empty() {
            PathBuf::from(".")
        } else if dir_display == "~/" {
            match home_dir {
                Some(home) => home.to_path_buf(),
                None => return vec![],
            }
        } else if let Some(rest) = dir_display.strip_prefix("~/") {
            match home_dir {
                Some(home) => home.join(rest),
                None => return vec![],
            }
        } else {
            PathBuf::from(dir_display)
        };

        let Ok(entries) = fs::read_dir(&resolved_dir) else {
            return vec![];
        };

        let mut matches = Vec::new();
        for entry in entries.filter_map(Result::ok) {
            let name_os = entry.file_name();
            let Some(name) = name_os.to_str() else {
                continue;
            };
            if !name.starts_with(file_prefix) {
                continue;
            }
            if name.starts_with('.') && !file_prefix.starts_with('.') {
                continue;
            }

            let is_dir = entry.path().is_dir();
            let mut suggestion = format!("{dir_display}{name}");
            if is_dir {
                suggestion.push('/');
            }
            matches.push(suggestion);
        }

        matches.sort();
        matches.truncate(limit);
        return matches;
    }

    let Some(path_str) = path_env else {
        return vec![];
    };

    let mut seen = HashSet::new();
    let mut matches = Vec::new();

    for dir_str in path_str.split(':').filter(|s| !s.is_empty()) {
        let Ok(entries) = fs::read_dir(dir_str) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let name_os = entry.file_name();
            let Some(name) = name_os.to_str() else {
                continue;
            };
            if !name.starts_with(trimmed) || seen.contains(name) {
                continue;
            }
            if is_executable_file(&entry.path()) {
                seen.insert(name.to_string());
                matches.push(name.to_string());
            }
        }
    }

    matches.sort();
    matches.truncate(limit);
    matches
}

#[derive(Clone, Serialize)]
struct DiscoveryProgress {
    done: usize,
    total: usize,
}

#[tauri::command]
pub async fn discover_installed_apps(_app: tauri::AppHandle) -> Vec<DiscoveredApp> {
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(target_os = "macos")]
        {
            crate::macos_discovery::scan_macos_app_dirs(
                &crate::macos_discovery::default_macos_app_dirs(),
                |done, total| {
                    let _ = _app.emit("discovery-progress", DiscoveryProgress { done, total });
                },
            )
        }
        #[cfg(not(target_os = "macos"))]
        {
            scan_desktop_dirs_with_progress(&default_desktop_dirs(), |done, total| {
                let _ = _app.emit("discovery-progress", DiscoveryProgress { done, total });
            })
        }
    })
    .await
    .unwrap_or_default()
}

#[tauri::command]
pub async fn autocomplete_command(input: String) -> Vec<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let joined = std::env::join_paths(crate::paths::effective_path_dirs())
            .ok()
            .map(|os| os.to_string_lossy().into_owned());
        let home_dir = dirs::home_dir();
        complete_command_path(&input, joined.as_deref(), home_dir.as_deref(), 20)
    })
    .await
    .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempDiscoveryDir {
        root: PathBuf,
    }

    impl TempDiscoveryDir {
        fn new(tag: &str) -> Self {
            let unique = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let root = std::env::temp_dir().join(format!("sandbox-it-disc-{tag}-{unique}"));
            fs::create_dir_all(&root).unwrap();
            Self { root }
        }
    }

    impl Drop for TempDiscoveryDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn test_parse_desktop_entry_strips_field_codes_and_ignores_actions() {
        let content = r#"
[Desktop Entry]
Type=Application
Name=Mozilla Firefox
Comment=Browse the Web
Exec="/opt/firefox/firefox" --class="Firefox" %u --new-window %F
Icon=firefox
Terminal=false
Categories=Network;WebBrowser;
Keywords=Internet;WWW;Browser;
MimeType=text/html;application/xhtml+xml;

[Desktop Action new-private-window]
Name=Open a New Private Window
Exec=/opt/firefox/firefox --private-window
"#;
        let app = parse_desktop_entry(content, Path::new("/usr/share/applications/firefox.desktop"))
            .expect("valid desktop entry should parse");

        assert_eq!(app.id, "firefox");
        assert_eq!(app.name, "Mozilla Firefox");
        assert_eq!(app.command, "/opt/firefox/firefox");
        assert_eq!(app.args, vec!["--class=Firefox", "--new-window"]);
        assert_eq!(app.icon.as_deref(), Some("firefox"));
        assert!(!app.terminal);
        assert_eq!(app.categories, vec!["Network", "WebBrowser"]);
        assert_eq!(app.keywords, vec!["Internet", "WWW", "Browser"]);
        assert_eq!(app.mime_types, vec!["text/html", "application/xhtml+xml"]);
        assert_eq!(app.comment.as_deref(), Some("Browse the Web"));
    }

    #[test]
    fn test_parse_desktop_entry_skips_hidden_nodisplay_and_sandbox_it_launchers() {
        let hidden = "[Desktop Entry]\nType=Application\nName=Hidden\nExec=foo\nNoDisplay=true\n";
        assert!(parse_desktop_entry(hidden, Path::new("/usr/share/applications/hidden.desktop")).is_none());

        let link = "[Desktop Entry]\nType=Link\nName=Docs\nURL=https://example.com\n";
        assert!(parse_desktop_entry(link, Path::new("/usr/share/applications/link.desktop")).is_none());

        let own = "[Desktop Entry]\nType=Application\nName=Audacity (Sandboxed)\nExec=sandbox-it --run audacity\n";
        assert!(
            parse_desktop_entry(
                own,
                Path::new("/home/user/.local/share/applications/sandbox-it-audacity.desktop")
            )
            .is_none()
        );
    }

    #[test]
    fn test_scan_desktop_dirs_deduplicates_user_over_system() {
        let tmp = TempDiscoveryDir::new("scan");
        let user_dir = tmp.root.join("user");
        let sys_dir = tmp.root.join("sys");
        fs::create_dir_all(&user_dir).unwrap();
        fs::create_dir_all(&sys_dir).unwrap();

        fs::write(
            user_dir.join("audacity.desktop"),
            "[Desktop Entry]\nType=Application\nName=Audacity Custom\nExec=/usr/local/bin/audacity\n",
        )
        .unwrap();
        fs::write(
            sys_dir.join("audacity.desktop"),
            "[Desktop Entry]\nType=Application\nName=Audacity System\nExec=/usr/bin/audacity\n",
        )
        .unwrap();
        fs::write(
            sys_dir.join("alacritty.desktop"),
            "[Desktop Entry]\nType=Application\nName=Alacritty\nExec=alacritty\nTerminal=false\n",
        )
        .unwrap();

        let apps = scan_desktop_dirs(&[user_dir, sys_dir]);
        assert_eq!(apps.len(), 2);
        assert_eq!(apps[0].name, "Alacritty");
        assert_eq!(apps[1].name, "Audacity Custom");
        assert_eq!(apps[1].command, "/usr/local/bin/audacity");
    }

    #[test]
    fn test_scan_reports_real_progress() {
        let tmp = TempDiscoveryDir::new("progress");
        let dir = tmp.root.join("apps");
        fs::create_dir_all(&dir).unwrap();
        for i in 0..5 {
            fs::write(
                dir.join(format!("app{i}.desktop")),
                format!("[Desktop Entry]\nType=Application\nName=App{i}\nExec=/bin/true\n"),
            )
            .unwrap();
        }

        let mut events: Vec<(usize, usize)> = Vec::new();
        let apps = scan_desktop_dirs_with_progress(&[dir], |done, total| {
            events.push((done, total));
        });

        assert_eq!(apps.len(), 5);
        assert_eq!(events.last(), Some(&(5, 5)));
        for pair in events.windows(2) {
            assert!(pair[1].0 > pair[0].0);
        }
    }

    #[test]
    fn test_complete_command_path_scans_path_env_and_deduplicates() {
        let tmp = TempDiscoveryDir::new("path");
        let bin1 = tmp.root.join("bin1");
        let bin2 = tmp.root.join("bin2");
        fs::create_dir_all(&bin1).unwrap();
        fs::create_dir_all(&bin2).unwrap();

        for p in [bin1.join("opencode"), bin2.join("opencode"), bin2.join("openssl")] {
            fs::write(&p, b"#!/bin/sh\n").unwrap();
            let mut perms = fs::metadata(&p).unwrap().permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&p, perms).unwrap();
        }
        fs::write(bin1.join("open-readme.txt"), b"hello").unwrap();

        let path_env = format!("{}:{}", bin1.display(), bin2.display());
        let results = complete_command_path("open", Some(&path_env), None, 20);
        assert_eq!(results, vec!["opencode", "openssl"]);
    }

    #[test]
    fn test_complete_command_path_completes_filesystem_and_tilde_paths() {
        let tmp = TempDiscoveryDir::new("fs");
        let home = tmp.root.join("home");
        let scripts = home.join("scripts");
        fs::create_dir_all(&scripts).unwrap();
        fs::create_dir_all(scripts.join("sub")).unwrap();
        fs::write(scripts.join("run-agent.sh"), b"#!/bin/sh\n").unwrap();

        let results = complete_command_path("~/scripts/r", None, Some(&home), 20);
        assert_eq!(results, vec!["~/scripts/run-agent.sh"]);

        let dir_results = complete_command_path("~/scripts/", None, Some(&home), 20);
        assert_eq!(dir_results, vec!["~/scripts/run-agent.sh", "~/scripts/sub/"]);
    }
}
