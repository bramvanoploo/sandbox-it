use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use tauri::Emitter;

use crate::settings;

const UPDATE_EVENT: &str = "sandbox-it://update-state";
const GH_API_ROOT: &str = "https://api.github.com/repos/bramvanoploo/sandbox-it";

/// "v0.4.1" → "0.4.1"; unprefixed tags pass through unchanged.
pub(crate) fn strip_tag_prefix(tag: &str) -> &str {
    tag.strip_prefix('v').unwrap_or(tag)
}

/// Numeric major.minor.patch compare; unparseable parts count as 0.
fn parse_version(version: &str) -> [u64; 3] {
    let mut parts = [0u64; 3];
    for (i, part) in version.split('.').take(3).enumerate() {
        parts[i] = part.trim().parse().unwrap_or(0);
    }
    parts
}

pub(crate) fn is_newer(candidate: &str, baseline: &str) -> bool {
    parse_version(candidate) > parse_version(baseline)
}

/// Overlay shows once per update: seen empty (first launch) never shows.
pub(crate) fn needs_notes_overlay(seen: &str, current: &str) -> bool {
    !seen.is_empty() && seen != current
}

/// Pins the seen marker to `current` when empty (fresh install or upgrade from
/// before this feature), so no overlay shows that launch. Returns true when it
/// changed and the caller must persist.
pub(crate) fn ensure_notes_seen(s: &mut settings::AppSettings, current: &str) -> bool {
    if s.notes_seen_version.is_empty() {
        s.notes_seen_version = current.to_string();
        return true;
    }
    false
}

/// Hidden when the dismissed setting covers `latest` (equals it or is newer).
/// An empty dismissed setting covers nothing.
pub(crate) fn dismissed_covers(latest: Option<&str>, dismissed: &str) -> bool {
    latest.is_some_and(|l| dismissed == l || is_newer(dismissed, l))
}

/// What a check found: the newer version, where to view it, its notes, and
/// whether this install can self-update (plugin confirmed a signed manifest).
#[derive(Debug, Clone)]
pub(crate) struct ReleaseInfo {
    pub version: String,
    pub html_url: String,
    pub body: String,
    pub self_update: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum UpdateStatus {
    Idle,
    Checking,
    Available,
    Downloading,
    Error,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateState {
    pub status: UpdateStatus,
    pub current: String,
    pub latest: Option<String>,
    pub self_update: bool,
    pub html_url: Option<String>,
    pub error: Option<String>,
    pub dismissed: bool,
}

impl Default for UpdateState {
    fn default() -> Self {
        Self {
            status: UpdateStatus::Idle,
            current: String::new(),
            latest: None,
            self_update: false,
            html_url: None,
            error: None,
            dismissed: false,
        }
    }
}

static UPDATE_STATE: OnceLock<Mutex<UpdateState>> = OnceLock::new();

fn state_store() -> &'static Mutex<UpdateState> {
    UPDATE_STATE.get_or_init(|| Mutex::new(UpdateState::default()))
}

pub(crate) fn state_from_check(
    current: &str,
    result: Result<Option<ReleaseInfo>, String>,
) -> UpdateState {
    match result {
        Ok(Some(info)) if is_newer(&info.version, current) => UpdateState {
            status: UpdateStatus::Available,
            current: current.to_string(),
            latest: Some(info.version),
            self_update: info.self_update,
            html_url: Some(info.html_url),
            error: None,
            dismissed: false,
        },
        Ok(_) => UpdateState {
            status: UpdateStatus::Idle,
            current: current.to_string(),
            ..Default::default()
        },
        Err(err) => UpdateState {
            status: UpdateStatus::Error,
            current: current.to_string(),
            error: Some(err),
            ..Default::default()
        },
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn self_update_supported() -> bool {
    true
}

#[cfg(target_os = "linux")]
pub(crate) fn self_update_supported() -> bool {
    std::env::var_os("APPIMAGE").is_some()
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub(crate) fn self_update_supported() -> bool {
    false
}

/// Shared client with hard timeouts: a stalled GitHub connection must yield an
/// error state, not hang the sequential poller.
fn http_client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(5))
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .expect("reqwest client should build")
    })
}

async fn gh_release_json(url: &str) -> Result<serde_json::Value, String> {
    let resp = http_client()
        .get(url)
        .header("User-Agent", "sandbox-it")
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("GitHub API returned {}", resp.status()));
    }
    resp.json().await.map_err(|e| e.to_string())
}

fn gh_release_info(json: &serde_json::Value) -> ReleaseInfo {
    let pick = |key: &str| {
        json.get(key)
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string()
    };
    ReleaseInfo {
        version: strip_tag_prefix(&pick("tag_name")).to_string(),
        html_url: pick("html_url"),
        body: pick("body"),
        self_update: false,
    }
}

async fn gh_latest_release() -> Result<ReleaseInfo, String> {
    let json = gh_release_json(&format!("{GH_API_ROOT}/releases/latest")).await?;
    Ok(gh_release_info(&json))
}

async fn gh_release_by_tag(tag: &str) -> Result<ReleaseInfo, String> {
    let json = gh_release_json(&format!("{GH_API_ROOT}/releases/tags/{tag}")).await?;
    Ok(gh_release_info(&json))
}

fn set_and_emit(app: &tauri::AppHandle, state: UpdateState) {
    *state_store().lock().unwrap_or_else(|e| e.into_inner()) = state.clone();
    let _ = app.emit(UPDATE_EVENT, &state);
    // The tray badge dot and menu item mirror this state.
    crate::tray::refresh_for_update(app);
}

/// Plugin manifest first when self-update is possible; on a missing manifest
/// or manifest error, fall back to the GitHub API so users still see releases
/// before signed artifacts exist.
async fn check_for_release(app: &tauri::AppHandle) -> Result<Option<ReleaseInfo>, String> {
    if self_update_supported() {
        use tauri_plugin_updater::UpdaterExt;
        match app.updater().map_err(|e| e.to_string())?.check().await {
            Ok(Some(update)) => {
                return Ok(Some(ReleaseInfo {
                    version: update.version.clone(),
                    html_url: format!(
                        "https://github.com/bramvanoploo/sandbox-it/releases/tag/v{}",
                        update.version
                    ),
                    body: String::new(),
                    self_update: true,
                }));
            }
            // No newer entry, or no manifest yet: fall through to the API.
            Ok(None) | Err(_) => {}
        }
    }
    Ok(Some(gh_latest_release().await?))
}

/// Give a flaky check (e.g. network not yet up after wake) several chances
/// before the caller surfaces an error: up to `attempts` tries, `delay` between
/// failures. Returns the first success or the last error.
const CHECK_ATTEMPTS: usize = 10;
const CHECK_RETRY_DELAY: std::time::Duration = std::time::Duration::from_secs(5);

async fn retry_check<F, Fut>(
    mut check: F,
    attempts: usize,
    delay: std::time::Duration,
) -> Result<Option<ReleaseInfo>, String>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Result<Option<ReleaseInfo>, String>>,
{
    let mut last = String::from("update check failed");
    for attempt in 0..attempts {
        match check().await {
            Ok(value) => return Ok(value),
            Err(err) => {
                last = err;
                if attempt + 1 < attempts {
                    tokio::time::sleep(delay).await;
                }
            }
        }
    }
    Err(last)
}

async fn check_with_retry(app: &tauri::AppHandle) -> Result<Option<ReleaseInfo>, String> {
    retry_check(|| check_for_release(app), CHECK_ATTEMPTS, CHECK_RETRY_DELAY).await
}

async fn run_check(app: &tauri::AppHandle) {
    if demo_active() {
        return;
    }
    let current = app.package_info().version.to_string();
    let s = settings::load_settings();
    if !s.update_checks {
        set_and_emit(
            app,
            UpdateState {
                status: UpdateStatus::Idle,
                current,
                ..Default::default()
            },
        );
        return;
    }
    set_and_emit(
        app,
        UpdateState {
            status: UpdateStatus::Checking,
            current: current.clone(),
            ..Default::default()
        },
    );
    let mut state = state_from_check(&current, check_with_retry(app).await);
    if demo_active() {
        return;
    }
    state.dismissed =
        !state.self_update && dismissed_covers(state.latest.as_deref(), &s.dismissed_update_version);
    set_and_emit(app, state);
}

pub fn spawn_update_poller(app: tauri::AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            run_check(&app).await;
            tokio::time::sleep(std::time::Duration::from_secs(300)).await;
        }
    });
}

pub fn current_state() -> UpdateState {
    state_store().lock().unwrap_or_else(|e| e.into_inner()).clone()
}

#[tauri::command]
pub fn get_update_state() -> UpdateState {
    current_state()
}

#[tauri::command]
pub async fn dismiss_update(app: tauri::AppHandle) -> Result<(), String> {
    let state = current_state();
    // Dismissal only applies to installs that cannot self-update (spec).
    if state.self_update {
        return Err("dismissal only applies to installs that cannot self-update".to_string());
    }
    if demo_active() {
        // Demo dismissal stays in memory: never persist the mock version.
        let mut state = current_state();
        state.dismissed = true;
        set_and_emit(&app, state);
        return Ok(());
    }
    let latest = state.latest.ok_or("no update available")?;
    let mut s = settings::load_settings();
    s.dismissed_update_version = latest;
    settings::persist_settings(&s)?;
    let mut state = current_state();
    state.dismissed = true;
    set_and_emit(&app, state);
    Ok(())
}

#[tauri::command]
pub async fn start_update(app: tauri::AppHandle) -> Result<(), String> {
    run_update_flow(app).await
}

#[derive(Debug, Clone, Copy)]
pub enum DemoKind {
    Available,
    Error,
}

const DEMO_ERROR: &str = "Demo install failed (mock)";
const RELEASES_URL: &str = "https://github.com/bramvanoploo/sandbox-it/releases";

/// Mock "latest" one minor above current, so the demo never shows a downgrade.
fn demo_latest(current: &str) -> String {
    let parts: Vec<&str> = current.split('.').collect();
    if parts.len() >= 2 {
        if let (Ok(major), Ok(minor)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>()) {
            return format!("{major}.{}.0", minor + 1);
        }
    }
    current.to_string()
}

fn demo_state(kind: DemoKind, current: &str) -> UpdateState {
    match kind {
        DemoKind::Available => UpdateState {
            status: UpdateStatus::Available,
            current: current.to_string(),
            latest: Some(demo_latest(current)),
            self_update: false,
            html_url: Some(RELEASES_URL.to_string()),
            ..Default::default()
        },
        DemoKind::Error => UpdateState {
            status: UpdateStatus::Error,
            current: current.to_string(),
            error: Some(DEMO_ERROR.to_string()),
            ..Default::default()
        },
    }
}

static DEMO_ACTIVE: AtomicBool = AtomicBool::new(false);

fn demo_active() -> bool {
    DEMO_ACTIVE.load(Ordering::Relaxed)
}

fn set_demo(active: bool) {
    DEMO_ACTIVE.store(active, Ordering::Relaxed);
}

/// Dev-only: inject a mock update state through the normal emit path, or clear
/// it and resume the real check. Refused in release builds.
#[tauri::command]
pub async fn demo_update(app: tauri::AppHandle, kind: Option<String>) -> Result<UpdateState, String> {
    if !cfg!(debug_assertions) {
        return Err("demo unavailable in release builds".to_string());
    }
    match kind.as_deref() {
        None => {
            set_demo(false);
            run_check(&app).await;
            Ok(current_state())
        }
        Some("available") | Some("error") => {
            set_demo(true);
            let current = app.package_info().version.to_string();
            let kind = if kind.as_deref() == Some("available") {
                DemoKind::Available
            } else {
                DemoKind::Error
            };
            let state = demo_state(kind, &current);
            set_and_emit(&app, state.clone());
            Ok(state)
        }
        Some(_) => Err("unknown demo kind".to_string()),
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostUpdateState {
    pub needs_overlay: bool,
    pub version: String,
    pub notes: String,
    pub html_url: String,
}

/// Overlay data for the first launch after an update; notes come from the
/// tagged release, with a fallback URL when the fetch fails.
#[tauri::command]
pub async fn get_post_update_state(app: tauri::AppHandle) -> PostUpdateState {
    let current = app.package_info().version.to_string();
    let mut s = settings::load_settings();
    if ensure_notes_seen(&mut s, &current) {
        let _ = settings::persist_settings(&s);
    }
    let needs = needs_notes_overlay(&s.notes_seen_version, &current);
    let mut notes = String::new();
    let mut html_url = "https://github.com/bramvanoploo/sandbox-it/releases".to_string();
    if needs {
        if let Ok(release) = gh_release_by_tag(&format!("v{current}")).await {
            notes = release.body;
            html_url = release.html_url;
        }
    }
    PostUpdateState {
        needs_overlay: needs,
        version: current,
        notes,
        html_url,
    }
}

#[tauri::command]
pub async fn mark_notes_seen(app: tauri::AppHandle) -> Result<(), String> {
    let current = app.package_info().version.to_string();
    let mut s = settings::load_settings();
    s.notes_seen_version = current;
    settings::persist_settings(&s)
}

/// One flow for banner and tray: self-update installs after confirmation and
/// restarts; anything else opens the release page.
pub(crate) async fn run_update_flow(app: tauri::AppHandle) -> Result<(), String> {
    let state = current_state();
    if !state.self_update {
        let url = state.html_url.unwrap_or_else(|| {
            "https://github.com/bramvanoploo/sandbox-it/releases".to_string()
        });
        use tauri_plugin_opener::OpenerExt;
        app.opener().open_url(&url, None::<&str>).map_err(|e| e.to_string())?;
        return Ok(());
    }

    use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
    let latest = state.latest.clone().unwrap_or_default();
    let confirmed = app
        .dialog()
        .message(format!("Install {latest}? The app will restart."))
        .title("Update Sandbox-It")
        .buttons(MessageDialogButtons::YesNo)
        .blocking_show();
    if !confirmed {
        return Ok(());
    }

    let mut downloading = state.clone();
    downloading.status = UpdateStatus::Downloading;
    set_and_emit(&app, downloading);
    if let Err(err) = install_update(&app).await {
        let mut errored = state.clone();
        errored.status = UpdateStatus::Error;
        errored.error = Some(err.clone());
        set_and_emit(&app, errored);
        return Err(err);
    }
    app.restart()
}

async fn install_update(app: &tauri::AppHandle) -> Result<(), String> {
    use tauri_plugin_updater::UpdaterExt;
    let updater = app.updater().map_err(|e| e.to_string())?;
    let update = updater
        .check()
        .await
        .map_err(|e| e.to_string())?
        .ok_or("no update available")?;
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dismissed_covers_cases() {
        // Dismissed version equals or is newer than latest: covered (hidden).
        assert!(dismissed_covers(Some("0.4.2"), "0.4.2"));
        assert!(dismissed_covers(Some("0.4.2"), "0.4.3"));
        // Dismissed an older version: the newer one shows again.
        assert!(!dismissed_covers(Some("0.4.3"), "0.4.2"));
        // No latest known: nothing to cover.
        assert!(!dismissed_covers(None, "0.4.2"));
        // Empty dismissed setting covers nothing (fresh installs see updates).
        assert!(!dismissed_covers(Some("0.4.2"), ""));
    }

    #[test]
    fn default_state_is_idle() {
        assert_eq!(UpdateState::default().status, UpdateStatus::Idle);
    }

    #[test]
    fn needs_notes_overlay_cases() {
        // First launch (nothing seen) never shows the overlay.
        assert!(!needs_notes_overlay("", "0.4.1"));
        // Version changed since last seen: show once.
        assert!(needs_notes_overlay("0.4.1", "0.4.2"));
        // Already seen this version: hidden.
        assert!(!needs_notes_overlay("0.4.2", "0.4.2"));
    }

    #[test]
    fn demo_state_cases() {
        let available = demo_state(DemoKind::Available, "0.4.1");
        assert_eq!(available.status, UpdateStatus::Available);
        assert_eq!(available.latest.as_deref(), Some("0.5.0"));
        assert!(!available.self_update);
        assert_eq!(
            available.html_url.as_deref(),
            Some("https://github.com/bramvanoploo/sandbox-it/releases")
        );
        assert_eq!(available.current, "0.4.1");
        assert!(!available.dismissed);

        let errored = demo_state(DemoKind::Error, "0.4.1");
        assert_eq!(errored.status, UpdateStatus::Error);
        assert!(errored.error.is_some());
        assert!(!errored.dismissed);
    }

    #[test]
    fn demo_latest_bumps_minor_and_falls_back() {
        assert_eq!(demo_latest("0.4.1"), "0.5.0");
        assert_eq!(demo_latest("1.9.3"), "1.10.0");
        assert_eq!(demo_latest("garbage"), "garbage");
    }

    #[test]
    fn gh_release_json_times_out_on_stalled_server() {
        // Server accepts and never answers: the client must time out, not hang.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                std::mem::forget(stream.unwrap());
            }
        });
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
            let _ = tx.send(rt.block_on(gh_release_json(&format!("http://{}/latest", addr))));
        });
        match rx.recv_timeout(std::time::Duration::from_secs(20)) {
            Ok(Err(_)) => {}
            Ok(Ok(_)) => panic!("stalled server must not yield a response"),
            Err(_) => panic!("request never completed: no HTTP timeout configured"),
        }
    }

    #[test]
    fn demo_flag_set_clear() {
        set_demo(true);
        assert!(demo_active());
        set_demo(false);
        assert!(!demo_active());
    }

    #[test]
    fn ensure_notes_seen_pins_empty_marker() {
        let mut s = settings::AppSettings::default();
        assert!(ensure_notes_seen(&mut s, "0.4.1"));
        assert_eq!(s.notes_seen_version, "0.4.1");
        // Already pinned: untouched, nothing to persist.
        assert!(!ensure_notes_seen(&mut s, "0.4.2"));
        assert_eq!(s.notes_seen_version, "0.4.1");
    }

    #[test]
    fn version_comparison_and_tag_prefix() {
        assert!(is_newer("0.4.2", "0.4.1"));
        assert!(!is_newer("0.4.1", "0.4.1"));
        assert!(!is_newer("0.3.9", "0.4.1"));
        // Malformed versions parse as 0.0.0.
        assert!(!is_newer("garbage", "0.0.1"));
        assert!(is_newer("0.0.2", "garbage"));
        assert_eq!(strip_tag_prefix("v0.4.1"), "0.4.1");
        assert_eq!(strip_tag_prefix("0.4.1"), "0.4.1");
    }

    #[test]
    fn retry_check_retries_until_success() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};
        let count = Arc::new(AtomicUsize::new(0));
        let seed = count.clone();
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let result = rt.block_on(retry_check(
            move || {
                let counter = seed.clone();
                async move {
                    let n = counter.fetch_add(1, Ordering::SeqCst) + 1;
                    if n < 3 {
                        Err("network down".to_string())
                    } else {
                        Ok(None)
                    }
                }
            },
            5,
            std::time::Duration::ZERO,
        ));
        assert!(result.is_ok());
        assert_eq!(count.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn retry_check_gives_up_after_all_attempts() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};
        let count = Arc::new(AtomicUsize::new(0));
        let seed = count.clone();
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let result = rt.block_on(retry_check(
            move || {
                let counter = seed.clone();
                async move {
                    counter.fetch_add(1, Ordering::SeqCst);
                    Err("still down".to_string())
                }
            },
            4,
            std::time::Duration::ZERO,
        ));
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "still down");
        assert_eq!(count.load(Ordering::SeqCst), 4);
    }

    #[test]
    fn state_from_check_maps_results() {
        let info = |version: &str, self_update: bool| ReleaseInfo {
            version: version.to_string(),
            html_url: "https://example.com/r".to_string(),
            body: String::new(),
            self_update,
        };

        let newer = state_from_check("0.4.1", Ok(Some(info("0.4.2", true))));
        assert_eq!(newer.status, UpdateStatus::Available);
        assert_eq!(newer.latest.as_deref(), Some("0.4.2"));
        assert_eq!(newer.html_url.as_deref(), Some("https://example.com/r"));
        assert!(newer.self_update);
        assert!(newer.error.is_none());

        let none = state_from_check("0.4.1", Ok(None));
        assert_eq!(none.status, UpdateStatus::Idle);
        assert!(none.latest.is_none());

        let err = state_from_check("0.4.1", Err("network".to_string()));
        assert_eq!(err.status, UpdateStatus::Error);
        assert_eq!(err.error.as_deref(), Some("network"));
        assert!(err.latest.is_none());

        // Not newer than current: stays idle, never "available".
        let same = state_from_check("0.4.2", Ok(Some(info("0.4.1", false))));
        assert_eq!(same.status, UpdateStatus::Idle);
    }
}