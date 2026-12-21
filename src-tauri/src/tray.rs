use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use tauri::image::Image;
use tauri::menu::{Menu, MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::tray::{TrayIcon, TrayIconBuilder};
#[cfg(target_os = "macos")]
use tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

use crate::profiles::presets::{list_categories, CategoryDefinition};
use crate::profiles::schema::{AppProfile, ProtectionLevel};
use crate::profiles::store::ProfileStore;
use crate::sessions::{SessionManager, SessionMode, SessionSummary};

const TRAY_ID: &str = "sandbox-it-tray";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayState {
    Idle,
    Strict,
    Balanced,
    Attention,
    Bypassed,
}

fn blend_pixel(buf: &mut [u8], x: i32, y: i32, rgba: [u8; 4]) {
    if !(0..32).contains(&x) || !(0..32).contains(&y) {
        return;
    }
    let idx = ((y as usize) * 32 + (x as usize)) * 4;
    buf[idx..idx + 4].copy_from_slice(&rgba);
}

fn inside_shield(nx: f32, ny: f32) -> bool {
    if !(-0.68..=0.72).contains(&ny) {
        return false;
    }
    let half_w = if ny < -0.15 {
        0.52
    } else {
        let t = (ny + 0.15) / 0.87;
        0.52 * (1.0 - t * t).max(0.0)
    };
    nx.abs() <= half_w
}

pub fn render_tray_icon_rgba(state: TrayState) -> (Vec<u8>, u32, u32) {
    let mut buf = vec![0u8; 32 * 32 * 4];
    let shield_fg = [235, 238, 245, 255];

    for y in 0..32i32 {
        let ny = (y as f32 - 15.5) / 15.5;
        for x in 0..32i32 {
            let nx = (x as f32 - 15.5) / 15.5;
            if !inside_shield(nx, ny) {
                continue;
            }
            let is_border = !inside_shield(nx - 0.14, ny)
                || !inside_shield(nx + 0.14, ny)
                || !inside_shield(nx, ny - 0.14)
                || !inside_shield(nx, ny + 0.14);

            match state {
                TrayState::Idle => {
                    if is_border {
                        blend_pixel(&mut buf, x, y, shield_fg);
                    }
                }
                TrayState::Bypassed => {
                    // Slashed shield
                    let on_slash = (nx - ny).abs() < 0.11;
                    if !on_slash {
                        blend_pixel(&mut buf, x, y, shield_fg);
                    }
                }
                TrayState::Strict | TrayState::Balanced | TrayState::Attention => {
                    blend_pixel(&mut buf, x, y, shield_fg);
                }
            }
        }
    }

    // Inner glyph to differentiate Strict (lock notch) vs Balanced (check) even without color
    match state {
        TrayState::Strict => {
            for y in 12..19 {
                for x in 13..19 {
                    blend_pixel(&mut buf, x, y, [24, 24, 27, 255]);
                }
            }
        }
        TrayState::Balanced => {
            for (dx, dy) in [(-3, 1), (-2, 2), (-1, 3), (0, 2), (1, 1), (2, 0), (3, -1)] {
                blend_pixel(&mut buf, 16 + dx, 15 + dy, [24, 24, 27, 255]);
                blend_pixel(&mut buf, 16 + dx, 16 + dy, [24, 24, 27, 255]);
            }
        }
        _ => {}
    }

    // Status dot in bottom-right corner
    let dot_color = match state {
        TrayState::Idle => None,
        TrayState::Strict => Some([34, 197, 94, 255]),     // Green
        TrayState::Balanced => Some([59, 130, 246, 255]),  // Blue
        TrayState::Attention => Some([245, 158, 11, 255]), // Amber
        TrayState::Bypassed => Some([239, 68, 68, 255]),   // Red
    };

    if let Some(dot) = dot_color {
        for y in 20..31i32 {
            for x in 20..31i32 {
                let dx = (x as f32) - 25.0;
                let dy = (y as f32) - 25.0;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist <= 4.3 {
                    blend_pixel(&mut buf, x, y, dot);
                } else if dist <= 5.5 {
                    blend_pixel(&mut buf, x, y, [18, 20, 26, 255]);
                }
            }
        }
    }

    (buf, 32, 32)
}

/// Per-app tray icon: the app's icon scaled to 32×32 with the Sandbox-It
/// shield badge (state-colored dot) in the lower-right corner. No decodable
/// app icon → the plain shield icon.
pub(crate) fn render_app_tray_icon(app_png: Option<&[u8]>, state: TrayState) -> (Vec<u8>, u32, u32) {
    let Some(img) = app_png.and_then(|b| image::load_from_memory(b).ok()) else {
        return render_tray_icon_rgba(state);
    };
    // Preserve aspect: fit inside 32×32, centered on a transparent canvas.
    let scaled = img.thumbnail(32, 32).to_rgba8();
    let (iw, ih) = scaled.dimensions();
    let mut canvas = image::RgbaImage::new(32, 32);
    image::imageops::overlay(&mut canvas, &scaled, ((32 - iw) / 2) as i64, ((32 - ih) / 2) as i64);
    let mut buf = canvas.into_raw();

    // Shield badge, center (25, 25), half-size 8 px — reuses the global
    // shield's normalized geometry. Dark outline keeps it readable on any icon.
    const CX: f32 = 25.0;
    const CY: f32 = 25.0;
    const S: f32 = 8.0;
    for y in 15..32i32 {
        for x in 15..32i32 {
            let nx = (x as f32 - CX) / S;
            let ny = (y as f32 - CY) / S;
            if inside_shield(nx, ny) {
                blend_pixel(&mut buf, x, y, [235, 238, 245, 255]);
            } else {
                let on = inside_shield((x as f32 - CX) / (S + 2.0), (y as f32 - CY) / (S + 2.0));
                if on {
                    blend_pixel(&mut buf, x, y, [18, 20, 26, 255]);
                }
            }
        }
    }

    let dot_color = match state {
        TrayState::Strict => Some([34, 197, 94, 255]),
        TrayState::Balanced => Some([59, 130, 246, 255]),
        TrayState::Attention => Some([245, 158, 11, 255]),
        TrayState::Bypassed => Some([239, 68, 68, 255]),
        TrayState::Idle => None,
    };
    if let Some(dot) = dot_color {
        for y in 20..30i32 {
            for x in 20..30i32 {
                let dx = (x as f32) - CX;
                let dy = (y as f32) - CY;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist <= 2.6 {
                    blend_pixel(&mut buf, x, y, dot);
                } else if dist <= 3.6 {
                    blend_pixel(&mut buf, x, y, [18, 20, 26, 255]);
                }
            }
        }
    }

    (buf, 32, 32)
}

pub fn compute_tray_state(
    sessions: &[SessionSummary],
    pending_asks: usize,
    profiles: &[AppProfile],
    categories: &[CategoryDefinition],
) -> TrayState {
    if sessions.iter().any(|s| s.mode == SessionMode::Bypassed) {
        return TrayState::Bypassed;
    }

    if pending_asks > 0 || sessions.iter().any(|s| s.blocked_count > 0) {
        return TrayState::Attention;
    }

    let Some(primary) = sessions.first() else {
        return TrayState::Idle;
    };

    session_tray_state(primary, 0, profiles, categories)
}

/// State for one session's own tray icon — same priority rules as the global
/// tray state, scoped to a single session.
pub(crate) fn session_tray_state(
    session: &SessionSummary,
    pending_asks: usize,
    profiles: &[AppProfile],
    categories: &[CategoryDefinition],
) -> TrayState {
    if session.mode == SessionMode::Bypassed {
        return TrayState::Bypassed;
    }
    if pending_asks > 0 || session.blocked_count > 0 {
        return TrayState::Attention;
    }
    if let Some(profile) = profiles.iter().find(|p| p.id == session.profile_id) {
        if !profile.customized {
            if let Some(cat) = categories.iter().find(|c| c.id == profile.category) {
                // The session's launched preset, not the profile's current
                // one — they diverge after a live profile edit.
                if let Some(preset) = cat.presets.iter().find(|pr| pr.id == session.preset_id) {
                    if preset.protection_level == ProtectionLevel::Strict {
                        return TrayState::Strict;
                    }
                }
            }
        }
    }
    TrayState::Balanced
}

/// Human-readable preset label for a session's menu header; raw id when the
/// category/preset is unknown (profile deleted, custom preset).
pub(crate) fn app_tray_preset_label(
    session: &SessionSummary,
    profile: Option<&AppProfile>,
    categories: &[CategoryDefinition],
) -> String {
    if let Some(profile) = profile {
        if let Some(cat) = categories.iter().find(|c| c.id == profile.category) {
            if let Some(preset) = cat.presets.iter().find(|pr| pr.id == session.preset_id) {
                return preset.label.clone();
            }
        }
    }
    session.preset_id.clone()
}

pub(crate) fn build_app_tray_menu(
    app: &AppHandle,
    session: &SessionSummary,
    counts: (usize, usize),
    profile: Option<&AppProfile>,
    categories: &[CategoryDefinition],
) -> Result<Menu<tauri::Wry>, String> {
    let header = match session.mode {
        SessionMode::Bypassed => format!(
            "{} — Unprotected (Bypassed)",
            session.profile_name
        ),
        SessionMode::Sandboxed => format!(
            "{} — {}",
            session.profile_name,
            app_tray_preset_label(session, profile, categories)
        ),
    };
    let mut builder = MenuBuilder::new(app);
    builder = builder
        .item(
            &MenuItemBuilder::with_id("app_header", header)
                .enabled(false)
                .build(app)
                .map_err(|e| e.to_string())?,
        )
        .separator()
        .item(
            &MenuItemBuilder::with_id(
                "app_counts",
                format!("{} allowed · {} blocked", counts.0, counts.1),
            )
            .enabled(false)
            .build(app)
            .map_err(|e| e.to_string())?,
        )
        .separator();

    if session.pending_ask_count > 0 {
        builder = builder.text(
            format!("open-prompts:{}", session.profile_id),
            format!(
                "{} permission prompt(s) waiting…",
                session.pending_ask_count
            ),
        );
    }
    builder = builder
        .text(format!("focus:{}", session.profile_id), "Focus window")
        .text(
            format!("open-app:{}", session.profile_id),
            format!("Open {} Settings…", session.profile_name),
        );

    if let Some(profile) = profile {
        if let Some(cat) = categories.iter().find(|c| c.id == profile.category) {
            let mut preset_sub = SubmenuBuilder::new(app, "Switch Protection Level");
            for preset in &cat.presets {
                let marker = if preset.id == profile.preset_id && !profile.customized {
                    "● "
                } else {
                    "○ "
                };
                let item_id = format!("preset:{}:{}", profile.id, preset.id);
                preset_sub = preset_sub.text(item_id, format!("{marker}{}", preset.label));
            }
            builder = builder.item(&preset_sub.build().map_err(|e| e.to_string())?);
        }
    }

    builder = builder.separator();
    if session.mode == SessionMode::Bypassed {
        builder = builder.text(
            format!("reenable:{}", session.profile_id),
            "Re-enable Sandbox (Restart)",
        );
    } else {
        builder = builder.text(
            format!("disable:{}", session.profile_id),
            "Disable Sandbox (Restart Unprotected)…",
        );
    }
    builder = builder.text(format!("close:{}", session.profile_id), "Close Application");

    builder
        .text("quit-tray", "Quit Sandbox-It (keeps running apps alive)")
        .build()
        .map_err(|e| e.to_string())
}

fn focus_and_navigate(app: &AppHandle, profile_id: Option<&str>, tab: &str) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
    if let Some(id) = profile_id {
        let _ = app.emit(
            "sandbox-it://navigate",
            serde_json::json!({ "profileId": id, "tab": tab }),
        );
    }
}

/// Bring the sandboxed app's window to the front. The session pid is the
/// sidecar's, so the app process is resolved by walking the process tree at
/// click time. Best-effort: no window (CLI/TUI) or no focus tooling → no-op.
pub(crate) fn focus_session_app(app: &AppHandle, profile_id: &str) {
    let manager = app.state::<SessionManager>();
    let Some(session) = manager
        .list_sessions()
        .into_iter()
        .find(|s| s.profile_id == profile_id)
    else {
        return;
    };

    #[cfg(target_os = "macos")]
    let parentage: std::collections::HashMap<u32, u32> = crate::escape::ps_process_table()
        .into_iter()
        .map(|(pid, ppid, _)| (pid, ppid))
        .collect();
    #[cfg(target_os = "linux")]
    let parentage = crate::escape::parentage("/proc");

    let children = crate::escape::children_of(&parentage);
    let pids = crate::escape::descendants(session.pid, &children);

    #[cfg(target_os = "macos")]
    {
        // Activate the first descendant that is a running GUI app; the inner
        // app wins over wrapper ancestors because only GUI apps are listed.
        let pid_args: Vec<String> = pids.iter().map(|p| p.to_string()).collect();
        let _ = std::process::Command::new("/usr/bin/osascript")
            .args([
                "-l",
                "JavaScript",
                "-e",
                r#"function run(argv) {
  ObjC.import('AppKit');
  var want = argv.map(Number);
  var apps = $.NSWorkspace.sharedWorkspace.runningApplications;
  for (var i = 0; i < apps.count; i++) {
    var a = apps.objectAtIndex(i);
    if (want.indexOf(a.processIdentifier) >= 0) {
      a.activate();
      return true;
    }
  }
  return false;
}"#,
            ])
            .args(pid_args)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
    #[cfg(target_os = "linux")]
    {
        // X11/WSLg only; native Wayland windows can't be focused externally.
        for pid in pids {
            let _ = std::process::Command::new("xdotool")
                .args(["search", "--pid", &pid.to_string(), "windowactivate"])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
        }
    }
}

fn build_tray_menu(
    app: &AppHandle,
    sessions: &[SessionSummary],
    pending_asks: usize,
    profiles: &[AppProfile],
    categories: &[CategoryDefinition],
) -> Result<Menu<tauri::Wry>, String> {
    let mut builder = MenuBuilder::new(app);

    if let Some(active) = sessions.first() {
        let status_label = match active.mode {
            SessionMode::Bypassed => format!("{} — Unprotected (Bypassed)", active.profile_name),
            SessionMode::Sandboxed => format!("{} — Protected ({})", active.profile_name, active.preset_id),
        };
        builder = builder
            .text("header_noop", status_label)
            .separator();

        if let Some(profile) = profiles.iter().find(|p| p.id == active.profile_id) {
            if let Some(cat) = categories.iter().find(|c| c.id == profile.category) {
                let mut preset_sub = SubmenuBuilder::new(app, "Switch Protection Level");
                for preset in &cat.presets {
                    let marker = if preset.id == profile.preset_id && !profile.customized {
                        "● "
                    } else {
                        "○ "
                    };
                    let item_id = format!("preset:{}:{}", profile.id, preset.id);
                    preset_sub = preset_sub.text(item_id, format!("{marker}{}", preset.label));
                }
                builder = builder.item(&preset_sub.build().map_err(|e| e.to_string())?);
            }
        }

        if active.mode == SessionMode::Bypassed {
            builder = builder.text(
                format!("reenable:{}", active.profile_id),
                "Re-enable Sandbox (Restart)",
            );
        } else {
            builder = builder.text(
                format!("disable:{}", active.profile_id),
                "Disable Sandbox (Restart Unprotected)…",
            );
        }

        builder = builder.separator();

        if pending_asks > 0 {
            builder = builder.text(
                format!("open-prompts:{}", active.profile_id),
                format!("{pending_asks} permission prompt(s) waiting…"),
            );
        }
        if active.blocked_count > 0 {
            builder = builder.text(
                format!("open-activity:{}", active.profile_id),
                format!("{} action(s) blocked — View Activity", active.blocked_count),
            );
        }

        builder = builder.text(
            format!("open-app:{}", active.profile_id),
            format!("Open {} Settings…", active.profile_name),
        );

        if sessions.len() > 1 {
            let mut others = SubmenuBuilder::new(app, format!("Other Running Apps ({})", sessions.len() - 1));
            for other in sessions.iter().skip(1) {
                others = others.text(
                    format!("open-app:{}", other.profile_id),
                    format!("{} — {}", other.profile_name, other.preset_id),
                );
            }
            builder = builder
                .separator()
                .item(&others.build().map_err(|e| e.to_string())?);
        }
    } else {
        let header = MenuItemBuilder::with_id("header_idle", "Sandbox-It — Idle")
            .enabled(false)
            .build(app)
            .map_err(|e| e.to_string())?;
        builder = builder.item(&header).separator();

        if !profiles.is_empty() {
            let mut quick = SubmenuBuilder::new(app, "Launch Protected App");
            for p in profiles.iter().take(8) {
                quick = quick.text(format!("launch:{}", p.id), &p.name);
            }
            builder = builder.item(&quick.build().map_err(|e| e.to_string())?).separator();
        }
    }

    builder
        .text("open-main", "Open Sandbox-It")
        .text("quit-tray", "Quit Tray (keeps running apps alive)")
        .build()
        .map_err(|e| e.to_string())
}

pub(crate) fn handle_tray_menu_event(app: &AppHandle, id: &str) {
    if id == "open-main" {
        focus_and_navigate(app, None, "overview");
    } else if id == "quit-tray" {
        // Intentionally exits UI/tray without killing detached/sidecar processes.
        app.state::<SessionManager>().set_keep_sessions_on_exit(true);
        app.exit(0);
    } else if let Some(pid) = id.strip_prefix("open-app:") {
        focus_and_navigate(app, Some(pid), "overview");
    } else if let Some(pid) = id.strip_prefix("open-activity:") {
        focus_and_navigate(app, Some(pid), "activity");
    } else if let Some(pid) = id.strip_prefix("open-prompts:") {
        focus_and_navigate(app, Some(pid), "prompts");
    } else if let Some(pid) = id.strip_prefix("launch:") {
        let app_c = app.clone();
        let pid = pid.to_string();
        std::thread::spawn(move || {
            if let Ok(profile) = ProfileStore::from_default_paths().and_then(|s| s.get(&pid)) {
                let _ = app_c.state::<SessionManager>().launch_sandboxed(&app_c, profile);
            }
        });
    } else if let Some(pid) = id.strip_prefix("disable:") {
        let app_c = app.clone();
        let pid = pid.to_string();
        std::thread::spawn(move || {
            let _ = app_c.state::<SessionManager>().restart_unprotected(&app_c, &pid);
        });
    } else if let Some(pid) = id.strip_prefix("reenable:") {
        let app_c = app.clone();
        let pid = pid.to_string();
        std::thread::spawn(move || {
            let mgr = app_c.state::<SessionManager>();
            let _ = mgr.stop_session(&app_c, &pid);
            if let Ok(profile) = ProfileStore::from_default_paths().and_then(|s| s.get(&pid)) {
                let _ = mgr.launch_sandboxed(&app_c, profile);
            }
        });
    } else if let Some(pid) = id.strip_prefix("close:") {
        let app_c = app.clone();
        let pid = pid.to_string();
        std::thread::spawn(move || {
            let _ = app_c.state::<SessionManager>().stop_session(&app_c, &pid);
        });
    } else if let Some(pid) = id.strip_prefix("focus:") {
        let app_c = app.clone();
        let pid = pid.to_string();
        std::thread::spawn(move || focus_session_app(&app_c, &pid));
    } else if let Some(rest) = id.strip_prefix("preset:") {
        if let Some((pid, preset_id)) = rest.split_once(':') {
            let app_c = app.clone();
            let pid = pid.to_string();
            let preset_id = preset_id.to_string();
            std::thread::spawn(move || {
                let mgr = app_c.state::<SessionManager>();
                let seccomp = crate::sidecar::resolve_seccomp_path(&app_c);
                if let Ok(store) = ProfileStore::from_default_paths() {
                    if let Ok(existing) = store.get(&pid) {
                        let _ = mgr.stop_session(&app_c, &pid);
                        if let Ok(updated) = store.apply_preset(
                            &pid,
                            existing.category,
                            &preset_id,
                            false,
                            seccomp.as_deref(),
                        ) {
                            let _ = app_c.emit("sandbox-it://profile-updated", &updated);
                            let _ = mgr.launch_sandboxed(&app_c, updated);
                        }
                    }
                }
            });
        }
    }
}

pub fn init_tray(app: &AppHandle) -> Result<(), String> {
    let (rgba, w, h) = render_tray_icon_rgba(TrayState::Idle);
    let icon = Image::new_owned(rgba, w, h);

    let manager = app.state::<SessionManager>();
    let sessions = manager.list_sessions();
    let asks = manager.list_pending_asks().len();
    let profiles = ProfileStore::from_default_paths()
        .and_then(|s| s.list())
        .unwrap_or_default();
    let cats = list_categories();
    let menu = build_tray_menu(app, &sessions, asks, &profiles, &cats)?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon)
        .tooltip("Sandbox-It")
        .menu(&menu)
        .on_menu_event(|app, event| handle_tray_menu_event(app, event.id().as_ref()))
        .build(app)
        .map_err(|e| format!("Failed to initialize tray icon: {e}"))?;

    sync_app_trays(app);
    Ok(())
}

static APP_TRAY_IDS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

/// Keeps per-session tray icons in sync with the session list: one icon per
/// running app (app icon + shield badge) replaces the global icon while
/// `per_app_tray_icons` is on and ≥1 app runs; the global icon returns when
/// the toggle is off or the last app exits. Unthrottled — stop+relaunch
/// sequences must not desync (the global `refresh_tray` throttle drops calls).
pub fn sync_app_trays(app: &AppHandle) {
    let Some(global): Option<TrayIcon<tauri::Wry>> = app.tray_by_id(TRAY_ID) else {
        return;
    };
    let registry = APP_TRAY_IDS.get_or_init(Default::default);
    let enabled = crate::settings::load_settings().per_app_tray_icons;
    let manager = app.state::<SessionManager>();
    let sessions = manager.list_sessions();

    // Toggle off or no running apps: remove every per-app tray and bring
    // the global icon back.
    if !enabled || sessions.is_empty() {
        let mut registry = registry.lock().unwrap();
        for id in registry.iter().cloned().collect::<Vec<_>>() {
            let _ = app.remove_tray_by_id(&id);
            registry.remove(&id);
        }
        let _ = global.set_visible(true);
        return;
    }

    let profiles = ProfileStore::from_default_paths()
        .and_then(|s| s.list())
        .unwrap_or_default();
    let cats = list_categories();

    let mut live: HashSet<String> = HashSet::new();
    for session in &sessions {
        let tray_id = format!("app-tray-{}", session.profile_id);
        live.insert(tray_id.clone());
        let profile = profiles.iter().find(|p| p.id == session.profile_id);
        let icon_name = match profile {
            Some(p) => p.icon.as_deref().unwrap_or(&p.name).to_string(),
            None => session.profile_name.clone(),
        };
        // Icon resolve is cached and cheap after first launch; a one-time
        // tree walk on the tray thread is acceptable (same as refresh_tray's
        // profile-store read).
        let app_png = crate::icons::resolve_app_icon_png(&icon_name);
        let state = session_tray_state(session, session.pending_ask_count, &profiles, &cats);
        let (rgba, w, h) = render_app_tray_icon(app_png.as_deref(), state);
        let icon = Image::new_owned(rgba, w, h);
        let counts = manager.network_event_counts(&session.profile_id);
        let menu = build_app_tray_menu(app, session, counts, profile, &cats);

        if let Some(tray) = app.tray_by_id(&tray_id) {
            let _ = tray.set_icon(Some(icon));
            if let Ok(menu) = menu {
                let _ = tray.set_menu(Some(menu));
            }
        } else {
            // No per-tray on_menu_event: Tauri dispatches every menu event
            // to all global listeners, so init_tray's single handler runs
            // each action exactly once instead of once per registered tray.
            let mut builder = TrayIconBuilder::with_id(&tray_id)
                .icon(icon)
                .tooltip(&session.profile_name);
            if let Ok(menu) = menu {
                builder = builder.menu(&menu);
            }
            // macOS: left-click focuses the app, right-click opens the menu.
            // Linux has no click events on this backend — click opens the menu.
            #[cfg(target_os = "macos")]
            {
                let app_c = app.clone();
                let pid = session.profile_id.clone();
                builder = builder
                    .show_menu_on_left_click(false)
                    .on_tray_icon_event(move |_tray, event| {
                        if let TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        } = event
                        {
                            // Off the main thread: ps + osascript can block.
                            let a = app_c.clone();
                            let p = pid.clone();
                            std::thread::spawn(move || focus_session_app(&a, &p));
                        }
                    });
            }
            let _ = builder.build(app);
        }
    }

    {
        let mut registry = registry.lock().unwrap();
        for id in registry.iter().cloned().collect::<Vec<_>>() {
            if !live.contains(&id) {
                let _ = app.remove_tray_by_id(&id);
                registry.remove(&id);
            }
        }
        registry.extend(live.iter().cloned());
    }
    let _ = global.set_visible(false);
}

static LAST_APP_SYNC: OnceLock<Mutex<Instant>> = OnceLock::new();

/// Throttled [sync_app_trays] for high-frequency activity events (a looping
/// app can emit blocked events in bursts); lifecycle changes use the
/// unthrottled path so stop+relaunch never desync.
pub fn sync_app_trays_throttled(app: &AppHandle) {
    let last = LAST_APP_SYNC.get_or_init(|| Mutex::new(Instant::now() - Duration::from_secs(1)));
    {
        let mut guard = last.lock().unwrap();
        if guard.elapsed() < Duration::from_millis(250) {
            return;
        }
        *guard = Instant::now();
    }
    sync_app_trays(app);
}

pub fn refresh_tray(app: &AppHandle) {
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};

    static LAST_REFRESH: OnceLock<Mutex<Instant>> = OnceLock::new();
    let lock = LAST_REFRESH.get_or_init(|| Mutex::new(Instant::now() - Duration::from_secs(1)));
    {
        let mut last = lock.lock().unwrap();
        if last.elapsed() < Duration::from_millis(250) {
            return;
        }
        *last = Instant::now();
    }

    let Some(tray): Option<TrayIcon<tauri::Wry>> = app.tray_by_id(TRAY_ID) else {
        return;
    };

    let manager = app.state::<SessionManager>();
    let sessions = manager.list_sessions();
    // Per-app mode with running apps: the global tray is hidden, skip its
    // icon/menu rebuild.
    if crate::settings::load_settings().per_app_tray_icons && !sessions.is_empty() {
        return;
    }
    let asks = manager.list_pending_asks().len();
    let profiles = ProfileStore::from_default_paths()
        .and_then(|s| s.list())
        .unwrap_or_default();
    let cats = list_categories();

    let state = compute_tray_state(&sessions, asks, &profiles, &cats);
    let (rgba, w, h) = render_tray_icon_rgba(state);
    let _ = tray.set_icon(Some(Image::new_owned(rgba, w, h)));

    if let Ok(menu) = build_tray_menu(app, &sessions, asks, &profiles, &cats) {
        let _ = tray.set_menu(Some(menu));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::presets::list_categories;
    use crate::profiles::schema::{
        AppCategory, AppTarget, AppType, FilesystemConfig, LauncherState, NetworkConfig,
        PromptsConfig, SandboxRuntimeConfig,
    };
    use crate::sessions::SessionMode;

    fn mk_profile(id: &str, category: AppCategory, preset_id: &str, customized: bool) -> AppProfile {
        AppProfile {
            schema_version: 1,
            id: id.to_string(),
            name: id.to_string(),
            app_type: AppType::Gui,
            category,
            preset_id: preset_id.to_string(),
            customized,
            custom_preset_id: None,
            inference_servers: None,
            expert_mode: false,
            icon: None,
            app_id: None,
            target: AppTarget {
                command: "/bin/true".to_string(),
                parameters: vec![],
                args: vec![],
                working_dir: None,
                chromium_proxy_hint: false,
            },
            launcher: LauncherState::default(),
            prompts: PromptsConfig::default(),
            sandbox: SandboxRuntimeConfig {
                capabilities: None,
                network: NetworkConfig::default(),
                filesystem: FilesystemConfig::default(),
                credentials: None,
                seccomp: None,
                ..Default::default()
            },
        }
    }

    fn mk_session(id: &str, preset_id: &str, mode: SessionMode, blocked: usize) -> SessionSummary {
        SessionSummary {
            profile_id: id.to_string(),
            profile_name: id.to_string(),
            pid: 1234,
            mode,
            preset_id: preset_id.to_string(),
            started_at: "2026-12-17T00:00:00.000Z".to_string(),
            blocked_count: blocked,
            pending_ask_count: 0,
        }
    }

    #[test]
    fn test_compute_tray_state_priority_order() {
        let cats = list_categories();
        let profiles = vec![
            mk_profile("audacity", AppCategory::AudioProduction, "offline-studio", false),
            mk_profile("firefox", AppCategory::WebBrowser, "safe-browsing", false),
        ];

        assert_eq!(compute_tray_state(&[], 0, &profiles, &cats), TrayState::Idle);

        let strict_session = vec![mk_session("audacity", "offline-studio", SessionMode::Sandboxed, 0)];
        assert_eq!(
            compute_tray_state(&strict_session, 0, &profiles, &cats),
            TrayState::Strict
        );

        let balanced_session = vec![mk_session("firefox", "safe-browsing", SessionMode::Sandboxed, 0)];
        assert_eq!(
            compute_tray_state(&balanced_session, 0, &profiles, &cats),
            TrayState::Balanced
        );

        let attention_session = vec![mk_session("audacity", "offline-studio", SessionMode::Sandboxed, 2)];
        assert_eq!(
            compute_tray_state(&attention_session, 0, &profiles, &cats),
            TrayState::Attention
        );
        assert_eq!(
            compute_tray_state(&strict_session, 1, &profiles, &cats),
            TrayState::Attention
        );

        let bypassed_session = vec![mk_session("audacity", "offline-studio", SessionMode::Bypassed, 0)];
        assert_eq!(
            compute_tray_state(&bypassed_session, 1, &profiles, &cats),
            TrayState::Bypassed
        );
    }

    #[test]
    fn test_session_tray_state_mirrors_global_priority() {
        let cats = list_categories();
        let profiles = vec![
            mk_profile("audacity", AppCategory::AudioProduction, "offline-studio", false),
            mk_profile("firefox", AppCategory::WebBrowser, "safe-browsing", false),
            mk_profile("custom-app", AppCategory::WebBrowser, "safe-browsing", true),
        ];

        assert_eq!(
            session_tray_state(&mk_session("audacity", "offline-studio", SessionMode::Sandboxed, 0), 0, &profiles, &cats),
            TrayState::Strict
        );
        assert_eq!(
            session_tray_state(&mk_session("firefox", "safe-browsing", SessionMode::Sandboxed, 0), 0, &profiles, &cats),
            TrayState::Balanced
        );
        assert_eq!(
            session_tray_state(&mk_session("custom-app", "safe-browsing", SessionMode::Sandboxed, 0), 0, &profiles, &cats),
            TrayState::Balanced
        );
        assert_eq!(
            session_tray_state(&mk_session("audacity", "offline-studio", SessionMode::Sandboxed, 3), 0, &profiles, &cats),
            TrayState::Attention
        );
        assert_eq!(
            session_tray_state(&mk_session("audacity", "offline-studio", SessionMode::Sandboxed, 0), 2, &profiles, &cats),
            TrayState::Attention
        );
        assert_eq!(
            session_tray_state(&mk_session("audacity", "offline-studio", SessionMode::Bypassed, 0), 0, &profiles, &cats),
            TrayState::Bypassed
        );
    }

    #[test]
    fn test_app_tray_preset_label_prefers_category_label() {
        let cats = list_categories();
        let profiles = vec![
            mk_profile("firefox", AppCategory::WebBrowser, "safe-browsing", false),
            mk_profile("ghost", AppCategory::WebBrowser, "safe-browsing", false),
        ];
        let session = mk_session("firefox", "safe-browsing", SessionMode::Sandboxed, 0);
        let profile = profiles.iter().find(|p| p.id == "firefox").unwrap();
        assert_eq!(
            app_tray_preset_label(&session, Some(profile), &cats),
            "Safe Browsing"
        );
        // Unknown preset falls back to the raw id.
        let odd = mk_session("firefox", "not-a-preset", SessionMode::Sandboxed, 0);
        assert_eq!(app_tray_preset_label(&odd, Some(profile), &cats), "not-a-preset");
        // No profile at all → raw id.
        assert_eq!(app_tray_preset_label(&session, None, &cats), "safe-browsing");
    }

    #[test]
    fn test_render_tray_icon_rgba_produces_valid_32x32_images_for_all_states() {
        let states = [
            TrayState::Idle,
            TrayState::Strict,
            TrayState::Balanced,
            TrayState::Attention,
            TrayState::Bypassed,
        ];
        let mut rendered = Vec::new();
        for state in states {
            let (rgba, w, h) = render_tray_icon_rgba(state);
            assert_eq!((w, h), (32, 32));
            assert_eq!(rgba.len(), 32 * 32 * 4);
            assert!(rgba.iter().any(|&b| b > 0));
            rendered.push(rgba);
        }
        for i in 0..rendered.len() {
            for j in (i + 1)..rendered.len() {
                assert_ne!(rendered[i], rendered[j], "states {i} and {j} look identical");
            }
        }
    }

    #[test]
    fn test_render_app_tray_icon_composites_and_falls_back() {
        // No app icon → identical to the global shield icon.
        let fallback = render_tray_icon_rgba(TrayState::Balanced);
        let (rgba, w, h) = render_app_tray_icon(None, TrayState::Balanced);
        assert_eq!(rgba, fallback.0);
        assert_eq!((w, h), (32, 32));

        // Valid 64×64 PNG source composites into 32×32 with state-colored badge.
        let mut png = Vec::new();
        image::DynamicImage::new_rgba8(64, 64)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let (strict, w, h) = render_app_tray_icon(Some(&png), TrayState::Strict);
        assert_eq!((w, h), (32, 32));
        assert_eq!(strict.len(), 32 * 32 * 4);
        assert!(strict.iter().any(|&b| b > 0));

        let (balanced, _, _) = render_app_tray_icon(Some(&png), TrayState::Balanced);
        assert_ne!(strict, balanced, "state dot color must differ");

        // Invalid PNG bytes fall back to the shield-only icon.
        let (garbage, _, _) = render_app_tray_icon(Some(b"not a png"), TrayState::Strict);
        assert_eq!(garbage, render_tray_icon_rgba(TrayState::Strict).0);
    }
}
