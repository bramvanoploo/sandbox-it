pub mod activity;
pub mod backends;
pub mod conflicts;
pub mod bridge;
pub mod catalog;
pub mod discovery;
pub mod icons;
pub mod inference;
pub mod launcher;
pub mod macos_discovery;
pub mod macos_launcher;
pub mod paths;
pub mod proc_tree;
pub mod profiles;
pub mod sessions;
pub mod settings;
pub mod sidecar;
pub mod theme;
pub mod tray;
pub mod tray_icon;
pub mod updates;
#[cfg(test)]
pub(crate) mod test_support;

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use tauri::{Emitter, Manager};

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingNavigation {
    pub profile_id: String,
    pub tab: String,
}

static TRAY_INIT_OK: AtomicBool = AtomicBool::new(false);
/// Set by the `--hidden` entry point: the launcher started us only to own the
/// tray, so no window and exit once the last session ends.
static HIDDEN_LAUNCH: AtomicBool = AtomicBool::new(false);

pub fn set_hidden_launch() {
    HIDDEN_LAUNCH.store(true, Ordering::Relaxed);
}

pub fn is_hidden_launch() -> bool {
    HIDDEN_LAUNCH.load(Ordering::Relaxed)
}

static WINDOW_SHOWN: AtomicBool = AtomicBool::new(false);

pub fn mark_window_shown() {
    WINDOW_SHOWN.store(true, Ordering::Relaxed);
}

static SESSION_ACTIVITY_EPOCH: AtomicU64 = AtomicU64::new(0);

/// Monotonic counter bumped on every session registration and removal so an
/// older idle-exit timer cannot kill a hidden GUI while a newer session is
/// starting up or just finished.
pub fn bump_session_epoch() -> u64 {
    SESSION_ACTIVITY_EPOCH.fetch_add(1, Ordering::SeqCst) + 1
}

#[derive(Debug, Clone, Copy)]
struct IdleExitInput {
    hidden_launch: bool,
    window_shown: bool,
    session_count: usize,
    expected_epoch: u64,
    current_epoch: u64,
}

#[derive(Debug, Clone, Copy)]
struct PreventExitInput {
    code_is_none: bool,
    tray_ok: bool,
    close_to_tray: bool,
    hidden_unshown: bool,
    session_count: usize,
}

/// A second concurrent `--hidden` GUI that lost the daemon lock must exit
/// immediately instead of creating a duplicate tray icon or orphaned window.
fn should_exit_duplicate_hidden_launch(hidden_launch: bool, daemon_bound: bool) -> bool {
    hidden_launch && !daemon_bound
}

/// A hidden launcher GUI exists only to own the tray, so it quits once its last
/// session ends — never while one is running, never after the user opened the
/// window, and never if session activity occurred while the timer was sleeping.
fn should_exit_when_idle(input: IdleExitInput) -> bool {
    input.hidden_launch
        && !input.window_shown
        && input.session_count == 0
        && input.expected_epoch == input.current_epoch
}

/// Prevent window-destroy exit when a usable tray host exists and either the
/// user chose close-to-tray, the GUI is still running hidden before its window
/// was ever shown, or at least one session is still active.
fn should_prevent_exit(input: PreventExitInput) -> bool {
    input.code_is_none
        && input.tray_ok
        && (input.close_to_tray || input.hidden_unshown || input.session_count > 0)
}

/// How long the idle check waits before quitting. The launcher allows 10 s for
/// the daemon socket to appear and bridges immediately after connecting, so a
/// launch arriving just as the last session ends registers well inside this
/// window. Generous margin: a stray orphan lingering 30 s beats cutting a
/// slow launcher off mid-bridge.
const IDLE_GRACE: std::time::Duration = std::time::Duration::from_secs(30);

/// Quit when idle, after a grace period. Called on session removal and once at
/// startup, so a hidden GUI that never receives a session (launcher failed, or
/// gave up waiting for the socket) still exits instead of lingering.
pub fn exit_if_idle(app: &tauri::AppHandle) {
    if !is_hidden_launch() || WINDOW_SHOWN.load(Ordering::Relaxed) {
        return;
    }
    let epoch = SESSION_ACTIVITY_EPOCH.load(Ordering::SeqCst);
    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(IDLE_GRACE);
        let count = handle.state::<sessions::SessionManager>().list_sessions().len();
        if !should_exit_when_idle(IdleExitInput {
            hidden_launch: is_hidden_launch(),
            window_shown: WINDOW_SHOWN.load(Ordering::Relaxed),
            session_count: count,
            expected_epoch: epoch,
            current_epoch: SESSION_ACTIVITY_EPOCH.load(Ordering::SeqCst),
        }) {
            return;
        }
        handle.exit(0);
    });
}
static PENDING_NAVIGATE: OnceLock<Mutex<Option<PendingNavigation>>> = OnceLock::new();

fn should_show_window(start_hidden: bool, tray_init_ok: bool) -> bool {
    !start_hidden || !tray_init_ok
}

pub fn apply_window_icon(app: &tauri::AppHandle, theme_mode: &str) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if let Some((rgba, w, h)) = theme::render_themed_app_icon_rgba(theme_mode) {
        let _ = window.set_icon(tauri::image::Image::new_owned(rgba, w, h));
    } else if let Some(icon) = app.default_window_icon().cloned() {
        let _ = window.set_icon(icon);
    }
}

pub fn apply_initial_window_bg(window: &tauri::WebviewWindow) {
    // Paint the native window in the theme's background while the webview loads,
    // so startup never flashes white. Detection is fast on macOS and omarchy/KDE
    // hosts; slower hosts simply keep the default until the color lands.
    let bg_window = window.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let settings = settings::load_settings();
        let theme = theme::detect_system_theme();
        let _ = bg_window.set_background_color(Some(theme::initial_window_background(
            &settings.theme_mode,
            &theme,
        )));
    });
}

/// Show the existing main window, or recreate it from config after it was
/// destroyed by close-to-tray / start-hidden. Returns `true` when recreated.
pub fn show_or_recreate_main_window(app: &tauri::AppHandle) -> bool {
    if let Some(window) = app.get_webview_window("main") {
        mark_window_shown();
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.emit("sandbox-it://window-visibility", true);
        let _ = window.set_focus();
        return false;
    }

    let Some(cfg) = app.config().app.windows.first() else {
        return false;
    };
    match tauri::WebviewWindowBuilder::from_config(app, cfg) {
        Ok(builder) => match builder.visible(true).build() {
            Ok(window) => {
                mark_window_shown();
                apply_initial_window_bg(&window);
                apply_window_icon(app, &settings::load_settings().theme_mode);
                let _ = window.show();
                let _ = window.set_focus();
                true
            }
            Err(err) => {
                eprintln!("sandbox-it: failed to recreate main window: {err}");
                false
            }
        },
        Err(err) => {
            eprintln!("sandbox-it: failed to configure recreated main window: {err}");
            false
        }
    }
}

pub fn set_pending_navigation(profile_id: String, tab: String) {
    let slot = PENDING_NAVIGATE.get_or_init(|| Mutex::new(None));
    *slot.lock().unwrap_or_else(|e| e.into_inner()) = Some(PendingNavigation { profile_id, tab });
}

#[tauri::command]
fn take_pending_navigation() -> Option<PendingNavigation> {
    let slot = PENDING_NAVIGATE.get_or_init(|| Mutex::new(None));
    slot.lock().unwrap_or_else(|e| e.into_inner()).take()
}

#[cfg(test)]
mod tests {
    use super::{
        should_exit_duplicate_hidden_launch, should_exit_when_idle, should_prevent_exit,
        should_show_window, IdleExitInput, PreventExitInput,
    };

    #[test]
    fn test_should_exit_duplicate_hidden_launch() {
        assert!(should_exit_duplicate_hidden_launch(true, false));
        assert!(!should_exit_duplicate_hidden_launch(true, true));
        assert!(!should_exit_duplicate_hidden_launch(false, false));
        assert!(!should_exit_duplicate_hidden_launch(false, true));
    }

    #[test]
    fn test_should_exit_when_idle() {
        let base = IdleExitInput {
            hidden_launch: true,
            window_shown: false,
            session_count: 0,
            expected_epoch: 5,
            current_epoch: 5,
        };
        assert!(should_exit_when_idle(base));
        assert!(!should_exit_when_idle(IdleExitInput { session_count: 1, ..base }));
        assert!(!should_exit_when_idle(IdleExitInput { window_shown: true, ..base }));
        assert!(!should_exit_when_idle(IdleExitInput { hidden_launch: false, ..base }));
        // Stale timer after session activity must not exit.
        assert!(!should_exit_when_idle(IdleExitInput { current_epoch: 6, ..base }));
    }

    #[test]
    fn test_should_prevent_exit() {
        let base = PreventExitInput {
            code_is_none: true,
            tray_ok: true,
            close_to_tray: false,
            hidden_unshown: false,
            session_count: 0,
        };
        // Explicit exit code (e.g. exit_if_idle calling handle.exit(0)) always exits.
        assert!(!should_prevent_exit(PreventExitInput {
            code_is_none: false,
            close_to_tray: true,
            hidden_unshown: true,
            session_count: 2,
            ..base
        }));
        // No usable tray host: cannot hide cleanly.
        assert!(!should_prevent_exit(PreventExitInput {
            tray_ok: false,
            close_to_tray: true,
            hidden_unshown: true,
            session_count: 2,
            ..base
        }));
        // Default close_to_tray=false: hidden unshown launch stays alive.
        assert!(should_prevent_exit(PreventExitInput { hidden_unshown: true, ..base }));
        // Default close_to_tray=false: window closed while sessions run stays alive.
        assert!(should_prevent_exit(PreventExitInput { session_count: 1, ..base }));
        // Default close_to_tray=false: normal window close with no sessions exits.
        assert!(!should_prevent_exit(base));
        // close_to_tray=true keeps alive even with no sessions.
        assert!(should_prevent_exit(PreventExitInput { close_to_tray: true, ..base }));
    }

    #[test]
    fn test_should_show_window_truth_table() {
        assert!(should_show_window(false, true));
        assert!(should_show_window(false, false));
        assert!(should_show_window(true, false));
        assert!(!should_show_window(true, true));
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[allow(unused_mut)]
    let mut builder = tauri::Builder::default();

    #[cfg(all(debug_assertions, feature = "mcp-bridge"))]
    {
        // Dev-only MCP bridge for AI tooling (tauri-mcp). Unauthenticated WebSocket,
        // so bind localhost only.
        builder = builder.plugin(
            tauri_plugin_mcp_bridge::Builder::new().bind_address("127.0.0.1").build(),
        );
    }

    #[cfg(feature = "e2e-testing")]
    {
        // Control server for @srsholmes/tauri-playwright e2e tests. Only active
        // when the app is built with --features e2e-testing; listens on
        // /tmp/tauri-playwright.sock (the plugin ignores socket env overrides).
        builder = builder.plugin(tauri_plugin_playwright::init_with_config(
            tauri_plugin_playwright::PluginConfig::new(),
        ));
    }

    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(sessions::SessionManager::default())
        .setup(|app| {
            let daemon_bound = bridge::start_daemon_socket_server(app.handle().clone());
            if should_exit_duplicate_hidden_launch(is_hidden_launch(), daemon_bound) {
                app.handle().exit(0);
                return Ok(());
            }
            updates::spawn_update_poller(app.handle().clone());
            let tray_result = tray::init_tray(app.handle());
            if let Err(err) = &tray_result {
                eprintln!("sandbox-it tray init warning: {err}");
            }
            let tray_ok = tray_result.is_ok() && tray::tray_host_available();
            TRAY_INIT_OK.store(tray_ok, Ordering::Relaxed);

            if let Some(window) = app.get_webview_window("main") {
                let app_settings = settings::load_settings();
                if should_show_window(app_settings.start_hidden || is_hidden_launch(), tray_ok) {
                    apply_initial_window_bg(&window);
                    apply_window_icon(app.handle(), &app_settings.theme_mode);
                    mark_window_shown();
                    let _ = window.show();
                } else {
                    // Destroy the hidden webview so no WebKit processes linger at idle.
                    let _ = window.destroy();
                    // Nothing will register a session for us unless the launcher
                    // bridges in; if it does not, exit rather than linger.
                    exit_if_idle(app.handle());
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            sidecar::check_env,
            theme::get_system_theme,
            inference::inference_probe_server,
            inference::inference_scan_ports,
            inference::inference_is_server_installed,
            profiles::list_categories,
            profiles::list_profiles,
            profiles::get_profile,
            profiles::create_profile_from_preset,
            profiles::save_profile,
            profiles::apply_preset_to_profile,
            profiles::apply_custom_preset_to_profile,
            profiles::delete_profile,
            profiles::list_custom_presets,
            profiles::save_custom_preset,
            profiles::promote_custom_preset,
            profiles::demote_custom_preset,
            profiles::delete_custom_preset,
            profiles::get_preset_baseline,
            discovery::discover_installed_apps,
            discovery::autocomplete_command,
            catalog::lookup_catalog_app,
            launcher::install_launcher,
            launcher::remove_launcher,
            sessions::launch_app,
            sessions::stop_app,
            sessions::restart_with_preset,
            sessions::restart_with_custom_preset,
            sessions::restart_app,
            sessions::restart_unprotected,
            sessions::list_sessions,
            sessions::list_activity,
            sessions::clear_activity,
            sessions::allow_blocked_domain,
            sessions::allow_blocked_path,
            sessions::deny_blocked_domain,
            conflicts::check_launch_conflicts,
            conflicts::stop_launch_conflicts,
            settings::get_app_settings,
            settings::set_app_settings,
            updates::get_update_state,
            updates::start_update,
            updates::dismiss_update,
            updates::get_post_update_state,
            updates::mark_notes_seen,
            updates::demo_update,
            icons::get_app_icon,
            take_pending_navigation,
        ])
        .build(tauri::generate_context!())
        .expect("error while building sandbox-it")
        .run(|app_handle, event| {
            if let tauri::RunEvent::ExitRequested { api, code, .. } = &event {
                let app_settings = settings::load_settings();
                let hidden_unshown = (is_hidden_launch() || app_settings.start_hidden)
                    && !WINDOW_SHOWN.load(Ordering::Relaxed);
                let session_count = app_handle
                    .state::<sessions::SessionManager>()
                    .list_sessions()
                    .len();
                if should_prevent_exit(PreventExitInput {
                    code_is_none: code.is_none(),
                    tray_ok: TRAY_INIT_OK.load(Ordering::Relaxed),
                    close_to_tray: app_settings.close_to_tray,
                    hidden_unshown,
                    session_count,
                }) {
                    api.prevent_exit();
                }
            }
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen {
                has_visible_windows: false,
                ..
            } = event
            {
                let _ = show_or_recreate_main_window(app_handle);
            }
            if let tauri::RunEvent::Exit = event {
                let manager = app_handle.state::<sessions::SessionManager>();
                if !manager.keep_sessions_on_exit() {
                    manager.stop_all_gui_sessions(app_handle);
                }
            }
        });
}
