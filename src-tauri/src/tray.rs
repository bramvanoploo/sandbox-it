use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use tauri::image::Image;
use tauri::menu::{Menu, MenuBuilder, MenuItem, MenuItemBuilder, Submenu, SubmenuBuilder};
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

/// Pointy-top regular hexagon distance metric (circumradius = 1 at edges along Y,
/// scaled by 2/sqrt(3) along X so all 6 sides are equidistant from the origin).
fn hex_radius(dx: f32, dy: f32) -> f32 {
    (dx.abs() * 1.1547005).max(dx.abs() * 0.57735027 + dy.abs())
}

const VAULT_FG: [u8; 4] = [235, 238, 245, 255];
const VAULT_FG_TOP: [u8; 4] = [215, 224, 240, 255];
const VAULT_FG_LEFT: [u8; 4] = [170, 180, 198, 255];
const DOT_OUTLINE: [u8; 4] = [18, 20, 26, 255];
const UPDATE_BADGE_COLOR: [u8; 4] = [59, 130, 246, 255]; // Blue

fn state_dot_color(state: TrayState) -> Option<[u8; 4]> {
    match state {
        TrayState::Idle => None,
        TrayState::Strict => Some([34, 197, 94, 255]),     // Green
        TrayState::Balanced => Some([59, 130, 246, 255]),  // Blue
        TrayState::Attention => Some([245, 158, 11, 255]), // Amber
        TrayState::Bypassed => Some([239, 68, 68, 255]),   // Red
    }
}

fn draw_status_dot(buf: &mut [u8], color: [u8; 4], cx: f32, cy: f32, r: f32, outline: f32) {
    for y in 0..32i32 {
        for x in 0..32i32 {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= r {
                blend_pixel(buf, x, y, color);
            } else if dist <= outline {
                blend_pixel(buf, x, y, DOT_OUTLINE);
            }
        }
    }
}

fn isometric_accent_color(accent: [u8; 3], dx: f32, dy: f32) -> [u8; 4] {
    let factor = if dy < 0.0 && dx.abs() * 0.57735027 < -dy {
        0.9
    } else if dx < 0.0 {
        0.65
    } else {
        1.0
    };
    [
        (accent[0] as f32 * factor).round().clamp(0.0, 255.0) as u8,
        (accent[1] as f32 * factor).round().clamp(0.0, 255.0) as u8,
        (accent[2] as f32 * factor).round().clamp(0.0, 255.0) as u8,
        255,
    ]
}

fn sample_vault_pixel(
    px: f32,
    py: f32,
    state: TrayState,
    accent: Option<[u8; 3]>,
) -> Option<[u8; 4]> {
    let dx = px - 15.5;
    let dy = py - 15.5;
    let r = hex_radius(dx, dy);

    // Diagonal slash across the vault when bypassed
    if state == TrayState::Bypassed && (dx - dy).abs() < 1.8 && r <= 12.8 {
        return None;
    }

    // Outer hexagonal chamber ring
    if (10.0..=12.6).contains(&r) {
        return Some(VAULT_FG);
    }

    // Inner vault cube/hex
    match state {
        TrayState::Idle => {
            if let Some(rgb) = accent {
                if r <= 6.2 {
                    return Some(isometric_accent_color(rgb, dx, dy));
                }
            } else if (4.4..=6.2).contains(&r) {
                return Some(VAULT_FG);
            }
        }
        TrayState::Strict => {
            if r <= 6.2 {
                // Dark lock notch inside the core so Strict is distinct without color
                if dx.abs() <= 1.8 && dy.abs() <= 1.8 {
                    return Some([24, 24, 27, 255]);
                }
                return Some(match accent {
                    Some(rgb) => isometric_accent_color(rgb, dx, dy),
                    None => VAULT_FG,
                });
            }
        }
        TrayState::Balanced => {
            if r <= 6.2 {
                if let Some(rgb) = accent {
                    return Some(isometric_accent_color(rgb, dx, dy));
                }
                // Subtle isometric 3-face shading cue
                if dy < 0.0 && dx.abs() * 0.57735027 < -dy {
                    return Some(VAULT_FG_TOP);
                } else if dx < 0.0 {
                    return Some(VAULT_FG_LEFT);
                }
                return Some(VAULT_FG);
            }
        }
        TrayState::Attention => {
            if r <= 6.2 {
                return Some(match accent {
                    Some(rgb) => isometric_accent_color(rgb, dx, dy),
                    None => VAULT_FG,
                });
            }
        }
        TrayState::Bypassed => {}
    }

    None
}

pub fn render_tray_icon_rgba(state: TrayState) -> (Vec<u8>, u32, u32) {
    render_tray_icon_rgba_with_accent(state, None, false)
}

pub fn render_tray_icon_rgba_with_accent(
    state: TrayState,
    accent: Option<[u8; 3]>,
    update_badge: bool,
) -> (Vec<u8>, u32, u32) {
    let mut buf = vec![0u8; 32 * 32 * 4];
    const SUBSAMPLES: [(f32, f32); 4] = [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)];

    for y in 0..32i32 {
        for x in 0..32i32 {
            let mut r_sum = 0f32;
            let mut g_sum = 0f32;
            let mut b_sum = 0f32;
            let mut a_sum = 0f32;
            for (ox, oy) in SUBSAMPLES {
                if let Some(px) = sample_vault_pixel(x as f32 + ox, y as f32 + oy, state, accent) {
                    r_sum += px[0] as f32;
                    g_sum += px[1] as f32;
                    b_sum += px[2] as f32;
                    a_sum += 1.0;
                }
            }
            if a_sum > 0.0 {
                let idx = ((y as usize) * 32 + (x as usize)) * 4;
                buf[idx] = (r_sum / a_sum).round() as u8;
                buf[idx + 1] = (g_sum / a_sum).round() as u8;
                buf[idx + 2] = (b_sum / a_sum).round() as u8;
                buf[idx + 3] = ((a_sum / 4.0) * 255.0).round() as u8;
            }
        }
    }

    // Status dot in bottom-right corner
    if let Some(dot) = state_dot_color(state) {
        draw_status_dot(&mut buf, dot, 25.0, 25.0, 4.3, 5.5);
    }

    // Update badge in the top-right corner; the state dot stays bottom-right.
    if update_badge {
        draw_status_dot(&mut buf, UPDATE_BADGE_COLOR, 25.5, 6.5, 3.0, 4.0);
    }

    (buf, 32, 32)
}

/// Per-app tray icon: the app's icon scaled to 32×32 with the Sandbox-It
/// Isometric Vault hex badge (state-colored dot) in the lower-right corner.
/// No decodable app icon → the plain vault tray icon.
pub(crate) fn render_app_tray_icon(app_png: Option<&[u8]>, state: TrayState) -> (Vec<u8>, u32, u32) {
    let Some(img) = app_png.and_then(|b| image::load_from_memory(b).ok()) else {
        let accent = crate::theme::theme_logo_accent(&crate::settings::load_settings().theme_mode);
        return render_tray_icon_rgba_with_accent(state, accent, false);
    };
    // Preserve aspect: fit inside 32×32, centered on a transparent canvas.
    let scaled = img.thumbnail(32, 32).to_rgba8();
    let (iw, ih) = scaled.dimensions();
    let mut canvas = image::RgbaImage::new(32, 32);
    image::imageops::overlay(&mut canvas, &scaled, ((32 - iw) / 2) as i64, ((32 - ih) / 2) as i64);
    let mut buf = canvas.into_raw();

    // Isometric Vault hex badge, center (25, 25), outer radius 6.5 px with dark outline.
    const CX: f32 = 25.0;
    const CY: f32 = 25.0;
    for y in 15..32i32 {
        for x in 15..32i32 {
            let r = hex_radius(x as f32 - CX, y as f32 - CY);
            if r <= 6.5 {
                blend_pixel(&mut buf, x, y, VAULT_FG);
            } else if r <= 8.0 {
                blend_pixel(&mut buf, x, y, DOT_OUTLINE);
            }
        }
    }

    if let Some(dot) = state_dot_color(state) {
        draw_status_dot(&mut buf, dot, CX, CY, 2.6, 3.6);
    }

    (buf, 32, 32)
}

fn compute_tray_state(
    sessions: &[SessionSummary],
    profiles: &[AppProfile],
    categories: &[CategoryDefinition],
) -> TrayState {
    if sessions.iter().any(|s| s.mode == SessionMode::Bypassed) {
        return TrayState::Bypassed;
    }

    if sessions.iter().any(|s| s.blocked_count > 0) {
        return TrayState::Attention;
    }

    let Some(primary) = sessions.first() else {
        return TrayState::Idle;
    };

    // Global icon judges the profile's current preset (unchanged behavior);
    // per-app icons judge the session's launched preset.
    let preset_id = profiles
        .iter()
        .find(|p| p.id == primary.profile_id)
        .map(|p| p.preset_id.as_str())
        .unwrap_or(primary.preset_id.as_str());
    session_tray_state(primary, preset_id, profiles, categories)
}

/// State for one session's own tray icon — same priority rules as the global
/// tray state, scoped to a single session. `preset_id` is the preset to judge:
/// the launched one per-app, the profile's current one for the global icon.
fn session_tray_state(
    session: &SessionSummary,
    preset_id: &str,
    profiles: &[AppProfile],
    categories: &[CategoryDefinition],
) -> TrayState {
    if session.mode == SessionMode::Bypassed {
        return TrayState::Bypassed;
    }
    if session.blocked_count > 0 {
        return TrayState::Attention;
    }
    let profile = profiles.iter().find(|p| p.id == session.profile_id);
    if profile.is_some_and(|p| !p.customized) {
        if let Some(cat) = session_category(profile, categories) {
            if cat
                .presets
                .iter()
                .any(|pr| pr.id == preset_id && pr.protection_level == ProtectionLevel::Strict)
            {
                return TrayState::Strict;
            }
        }
    }
    TrayState::Balanced
}

fn session_category<'a>(
    profile: Option<&AppProfile>,
    categories: &'a [CategoryDefinition],
) -> Option<&'a CategoryDefinition> {
    profile.and_then(|p| categories.iter().find(|c| c.id == p.category))
}

/// Human-readable preset label for a session's menu header; raw id when the
/// category/preset is unknown (profile deleted, custom preset).
fn app_tray_preset_label(
    session: &SessionSummary,
    profile: Option<&AppProfile>,
    categories: &[CategoryDefinition],
) -> String {
    session_category(profile, categories)
        .and_then(|cat| cat.presets.iter().find(|pr| pr.id == session.preset_id))
        .map(|preset| preset.label.clone())
        .unwrap_or_else(|| session.preset_id.clone())
}

/// A built per-app menu plus its counter items (the caller caches the items so
/// burst syncs can update counts in place without rebuilding the menu).
struct AppTrayMenu {
    menu: Menu<tauri::Wry>,
    allowed_item: MenuItem<tauri::Wry>,
    blocked_item: MenuItem<tauri::Wry>,
}

fn build_app_tray_menu(
    app: &AppHandle,
    session: &SessionSummary,
    counts: (usize, usize),
    profile: Option<&AppProfile>,
    categories: &[CategoryDefinition],
) -> Result<AppTrayMenu, String> {
    let header = match session.mode {
        SessionMode::Bypassed => format!("{} — Unprotected", session.profile_name),
        SessionMode::Sandboxed => format!(
            "{} — {}",
            session.profile_name,
            app_tray_preset_label(session, profile, categories)
        ),
    };
    let allowed_item = MenuItemBuilder::with_id("counts-allowed", format!("{} allowed", counts.0))
        .enabled(false)
        .build(app)
        .map_err(|e| e.to_string())?;
    let blocked_item = MenuItemBuilder::with_id("counts-blocked", format!("{} blocked", counts.1))
        .enabled(false)
        .build(app)
        .map_err(|e| e.to_string())?;
    let activity_item = MenuItemBuilder::with_id(
        &format!("open-activity:{}", session.profile_id),
        "View Activity",
    )
    .build(app)
    .map_err(|e| e.to_string())?;
    let mut builder = MenuBuilder::new(app);
    builder = builder
        .item(
            &MenuItemBuilder::with_id("app_title", "Sandbox-It")
                .enabled(false)
                .build(app)
                .map_err(|e| e.to_string())?,
        )
        .item(
            &MenuItemBuilder::with_id("app_header", header)
                .enabled(false)
                .build(app)
                .map_err(|e| e.to_string())?,
        )
        .separator()
        .item(&allowed_item)
        .item(&blocked_item)
        .item(&activity_item)
        .separator();

    builder = builder
        .text(format!("focus:{}", session.profile_id), "Focus window")
        .text(
            format!("open-app:{}", session.profile_id),
            format!("Open {} Settings…", session.profile_name),
        );

    if let Some(profile) = profile {
        if let Some(sub) = preset_submenu(app, profile, categories, session.preset_id.as_str()) {
            builder = builder.item(&sub);
        }
    }

    builder = builder.separator();
    builder = builder.item(&sandbox_toggle_item(app, &session.profile_id, session.mode)?);
    builder = builder.text(format!("close:{}", session.profile_id), "Close Application");

    let quit_enabled = tray_quit_available(app.state::<SessionManager>().list_sessions().len());
    let quit = MenuItemBuilder::with_id("quit-tray", tray_quit_label(true, quit_enabled))
        .enabled(quit_enabled)
        .build(app)
        .map_err(|e| e.to_string())?;

    let menu = builder.item(&quit).build().map_err(|e| e.to_string())?;
    Ok(AppTrayMenu {
        menu,
        allowed_item,
        blocked_item,
    })
}

fn focus_and_navigate(app: &AppHandle, profile_id: Option<&str>, tab: &str) {
    let recreated = crate::show_or_recreate_main_window(app);
    if let Some(id) = profile_id {
        if recreated {
            crate::set_pending_navigation(id.to_string(), tab.to_string());
        } else {
            let _ = app.emit(
                "sandbox-it://navigate",
                &crate::PendingNavigation {
                    profile_id: id.to_string(),
                    tab: tab.to_string(),
                },
            );
        }
    }
}

/// Bring the sandboxed app's window to the front. The session pid is the
/// sidecar's, so the app process is resolved by walking the process tree at
/// click time. Best-effort: no window (CLI/TUI) or no focus tooling → no-op.
fn focus_session_app(app: &AppHandle, profile_id: &str) {
    let manager = app.state::<SessionManager>();
    let Some(session) = manager
        .list_sessions()
        .into_iter()
        .find(|s| s.profile_id == profile_id)
    else {
        return;
    };

    #[cfg(target_os = "macos")]
    let parentage: std::collections::HashMap<u32, u32> = crate::proc_tree::ps_process_table()
        .into_iter()
        .map(|(pid, ppid, _)| (pid, ppid))
        .collect();
    #[cfg(target_os = "linux")]
    let parentage = crate::proc_tree::parentage("/proc");

    let children = crate::proc_tree::children_of(&parentage);
    let pids = crate::proc_tree::descendants(session.pid, &children);

    #[cfg(target_os = "macos")]
    {
        // Find the bundle id of the first descendant that is a running GUI app;
        // the inner app wins over wrapper ancestors because only GUI apps are listed.
        let pid_args: Vec<String> = pids.iter().map(|p| p.to_string()).collect();
        let bundle_id = std::process::Command::new("/usr/bin/osascript")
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
      // .js coerces the NSString to a plain JS string; without it osascript
      // prints "[id __NSCFString]", which is not a valid application id.
      var bid = a.bundleIdentifier.js;
      if (bid) return bid; // skip helper/wrapper processes with no bundle id
    }
  }
  return "";
}"#,
            ])
            .args(&pid_args)
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();

        // `open -b` activates the running instance and sends it a reopen, which
        // restores the window after it was closed. LaunchServices tracks the app,
        // so this never spawns a duplicate; AppleScript `activate` alone does not
        // trigger the reopen and leaves a windowless app empty.
        if !bundle_id.is_empty() {
            let _ = std::process::Command::new("/usr/bin/open")
                .args(["-b", &bundle_id])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
        }
    }
    #[cfg(target_os = "linux")]
    {
        // X11/WSLg only; native Wayland windows can't be focused externally.
        // xdotool first, wmctrl as fallback; neither installed → silent no-op.
        for pid in &pids {
            let _ = std::process::Command::new("xdotool")
                .args(["search", "--pid", &pid.to_string(), "windowactivate"])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
        }
        if let Ok(out) = std::process::Command::new("wmctrl")
            .args(["-l", "-p"])
            .output()
        {
            // "wid desktop pid host title…" — activate the first owned window.
            let owned = std::str::from_utf8(&out.stdout).unwrap_or("");
            let pid_strs: Vec<String> = pids.iter().map(|p| p.to_string()).collect();
            for line in owned.lines() {
                let mut cols = line.split_whitespace();
                if let (Some(wid), Some(_desktop), Some(owner)) =
                    (cols.next(), cols.next(), cols.next())
                {
                    if pid_strs.iter().any(|p| p.as_str() == owner) {
                        let _ = std::process::Command::new("wmctrl")
                            .args(["-i", "-a", wid])
                            .stdout(std::process::Stdio::null())
                            .stderr(std::process::Stdio::null())
                            .status();
                        break;
                    }
                }
            }
        }
    }
}

/// "Switch Protection Level" submenu shared by the global and per-app menus.
/// `active_preset` is the running session's launched preset, so the marker
/// agrees with the menu header (which names that preset).
fn preset_submenu(
    app: &AppHandle,
    profile: &AppProfile,
    categories: &[CategoryDefinition],
    active_preset: &str,
) -> Option<Submenu<tauri::Wry>> {
    let cat = session_category(Some(profile), categories)?;
    let mut sub = SubmenuBuilder::new(app, "Switch Protection Level");
    for preset in &cat.presets {
        let marker = if preset.id == active_preset && !profile.customized {
            "● "
        } else {
            "○ "
        };
        sub = sub.text(format!("preset:{}:{}", profile.id, preset.id), format!("{marker}{}", preset.label));
    }
    sub.build().ok()
}

fn sandbox_toggle_item(
    app: &AppHandle,
    profile_id: &str,
    mode: SessionMode,
) -> Result<MenuItem<tauri::Wry>, String> {
    let (id, label) = match mode {
        SessionMode::Bypassed => (format!("reenable:{}", profile_id), "Re-enable Sandbox (Restart)"),
        SessionMode::Sandboxed => (format!("disable:{}", profile_id), "Disable Sandbox (Restart Unprotected)…"),
    };
    MenuItemBuilder::with_id(id, label).build(app).map_err(|e| e.to_string())
}

/// Tray label when the update surface should show: an update is available,
/// the toggle is on, and the notice isn't dismissed. `None` hides both the
/// badge dot and the menu item.
fn update_menu_label() -> Option<String> {
    let state = crate::updates::current_state();
    if state.status != crate::updates::UpdateStatus::Available || state.dismissed {
        return None;
    }
    if !crate::settings::load_settings().update_checks {
        return None;
    }
    Some(format!(
        "Update available: {} → {}",
        state.current,
        state.latest.unwrap_or_default()
    ))
}

/// Quit would kill the only control surface while apps are running, so it is
/// unavailable until the last session ends.
fn tray_quit_available(session_count: usize) -> bool {
    session_count == 0
}

fn tray_quit_label(app_tray: bool, available: bool) -> &'static str {
    match (app_tray, available) {
        (true, true) => "Quit Sandbox-It",
        (true, false) => "Quit Sandbox-It (stop running apps first)",
        (false, true) => "Quit Tray",
        (false, false) => "Quit Tray (stop running apps first)",
    }
}

#[cfg(target_os = "linux")]
fn parse_sni_host_registered(stdout: &str, stderr: &str, success: bool) -> Option<bool> {
    if success {
        let trimmed = stdout.trim();
        if trimmed == "b true" || stdout.contains("boolean true") {
            return Some(true);
        }
        if trimmed == "b false" || stdout.contains("boolean false") {
            return Some(false);
        }
        return None;
    }
    if stderr.contains("ServiceUnknown")
        || stderr.contains("NameHasNoOwner")
        || stderr.contains("UnknownObject")
        || stderr.contains("not provided by any .service")
    {
        return Some(false);
    }
    None
}

/// Detect whether a visible system tray host exists so `--hidden` /
/// `start_hidden` can fall back to showing the window instead of vanishing.
/// Fail-open (`true`) when the probe tooling or bus is unavailable.
pub fn tray_host_available() -> bool {
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("WSL_DISTRO_NAME").is_some()
            || std::env::var_os("WSL_INTEROP").is_some()
        {
            return false;
        }
        let default_bus = std::env::var_os("XDG_RUNTIME_DIR")
            .map(std::path::PathBuf::from)
            .map(|d| d.join("bus"));
        let has_bus = std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some()
            || default_bus.as_deref().is_some_and(|p| p.exists());
        if !has_bus {
            return true;
        }
        let probes: [(&str, &[&str]); 2] = [
            (
                "busctl",
                &[
                    "--user",
                    "get-property",
                    "org.kde.StatusNotifierWatcher",
                    "/StatusNotifierWatcher",
                    "org.kde.StatusNotifierWatcher",
                    "IsStatusNotifierHostRegistered",
                ],
            ),
            (
                "dbus-send",
                &[
                    "--session",
                    "--print-reply",
                    "--dest=org.kde.StatusNotifierWatcher",
                    "/StatusNotifierWatcher",
                    "org.freedesktop.DBus.Properties.Get",
                    "string:org.kde.StatusNotifierWatcher",
                    "string:IsStatusNotifierHostRegistered",
                ],
            ),
        ];
        for (cmd, args) in probes {
            if let Ok(out) = crate::sidecar::run_command_with_timeout(
                std::path::Path::new(cmd),
                args,
                Duration::from_secs(1),
            ) {
                if let Some(present) = parse_sni_host_registered(
                    &String::from_utf8_lossy(&out.stdout),
                    &String::from_utf8_lossy(&out.stderr),
                    out.status.success(),
                ) {
                    return present;
                }
            }
        }
        true
    }
}

fn other_sessions_submenu_label(others: &[SessionSummary]) -> String {
    let blocked: usize = others.iter().map(|s| s.blocked_count).sum();
    if blocked > 0 {
        format!("Other Running Apps ({} · {blocked} blocked)", others.len())
    } else {
        format!("Other Running Apps ({})", others.len())
    }
}

fn other_session_menu_item(session: &SessionSummary) -> (String, String) {
    if session.blocked_count > 0 {
        (
            format!("open-activity:{}", session.profile_id),
            format!(
                "{} — {} ({} blocked)",
                session.profile_name, session.preset_id, session.blocked_count
            ),
        )
    } else {
        (
            format!("open-app:{}", session.profile_id),
            format!("{} — {}", session.profile_name, session.preset_id),
        )
    }
}

fn build_tray_menu(
    app: &AppHandle,
    sessions: &[SessionSummary],
    profiles: &[AppProfile],
    categories: &[CategoryDefinition],
) -> Result<Menu<tauri::Wry>, String> {
    let mut builder = MenuBuilder::new(app);

    if let Some(label) = update_menu_label() {
        builder = builder.text("update-start", label).separator();
    }

    if let Some(active) = sessions.first() {
        let status_label = match active.mode {
            SessionMode::Bypassed => format!("{} — Unprotected (Bypassed)", active.profile_name),
            SessionMode::Sandboxed => format!("{} — Protected ({})", active.profile_name, active.preset_id),
        };
        builder = builder
            .text("header_noop", status_label)
            .separator();

        if let Some(profile) = profiles.iter().find(|p| p.id == active.profile_id) {
            if let Some(sub) = preset_submenu(app, profile, categories, active.preset_id.as_str()) {
                builder = builder.item(&sub);
            }
        }

        builder = builder.item(&sandbox_toggle_item(app, &active.profile_id, active.mode)?);

        builder = builder.separator();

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
            let other_sessions = &sessions[1..];
            let mut others =
                SubmenuBuilder::new(app, other_sessions_submenu_label(other_sessions));
            for other in other_sessions {
                let (id, label) = other_session_menu_item(other);
                others = others.text(id, label);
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

    let quit_enabled = tray_quit_available(sessions.len());
    let quit = MenuItemBuilder::with_id("quit-tray", tray_quit_label(false, quit_enabled))
        .enabled(quit_enabled)
        .build(app)
        .map_err(|e| e.to_string())?;

    builder
        .text("open-main", "Open Sandbox-It")
        .item(&quit)
        .build()
        .map_err(|e| e.to_string())
}

#[derive(Debug, PartialEq)]
enum TrayMenuAction {
    OpenMain,
    Quit,
    Update,
    OpenApp(String),
    OpenActivity(String),
    Launch(String),
    Disable(String),
    Reenable(String),
    Close(String),
    Focus(String),
    Preset(String, String),
    Unknown,
}

/// Pure id → action mapping so the tray menu ids are unit-testable.
fn parse_tray_menu_id(id: &str) -> TrayMenuAction {
    if id == "open-main" {
        return TrayMenuAction::OpenMain;
    }
    if id == "quit-tray" {
        return TrayMenuAction::Quit;
    }
    if id == "update-start" {
        return TrayMenuAction::Update;
    }
    if let Some(pid) = id.strip_prefix("open-app:") {
        return TrayMenuAction::OpenApp(pid.to_string());
    }
    if let Some(pid) = id.strip_prefix("open-activity:") {
        return TrayMenuAction::OpenActivity(pid.to_string());
    }
    if let Some(pid) = id.strip_prefix("launch:") {
        return TrayMenuAction::Launch(pid.to_string());
    }
    if let Some(pid) = id.strip_prefix("disable:") {
        return TrayMenuAction::Disable(pid.to_string());
    }
    if let Some(pid) = id.strip_prefix("reenable:") {
        return TrayMenuAction::Reenable(pid.to_string());
    }
    if let Some(pid) = id.strip_prefix("close:") {
        return TrayMenuAction::Close(pid.to_string());
    }
    if let Some(pid) = id.strip_prefix("focus:") {
        return TrayMenuAction::Focus(pid.to_string());
    }
    if let Some(rest) = id.strip_prefix("preset:") {
        if let Some((pid, preset_id)) = rest.split_once(':') {
            return TrayMenuAction::Preset(pid.to_string(), preset_id.to_string());
        }
    }
    TrayMenuAction::Unknown
}

fn spawn_session_action(app: &AppHandle, profile_id: &str, action: impl FnOnce(AppHandle, String) + Send + 'static) {
    let app_c = app.clone();
    let pid = profile_id.to_string();
    std::thread::spawn(move || action(app_c, pid));
}

fn handle_tray_menu_event(app: &AppHandle, id: &str) {
    match parse_tray_menu_id(id) {
        TrayMenuAction::OpenMain => focus_and_navigate(app, None, "overview"),
        TrayMenuAction::Quit => {
            // Re-check at click time in case a session bridged in while the
            // menu was already open.
            if !tray_quit_available(app.state::<SessionManager>().list_sessions().len()) {
                return;
            }
            app.state::<SessionManager>().set_keep_sessions_on_exit(true);
            app.exit(0);
        }
        TrayMenuAction::Update => {
            let app_c = app.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = crate::updates::run_update_flow(app_c).await {
                    eprintln!("sandbox-it: update flow failed: {e}");
                }
            });
        }
        TrayMenuAction::OpenApp(pid) => focus_and_navigate(app, Some(pid.as_str()), "overview"),
        TrayMenuAction::OpenActivity(pid) => focus_and_navigate(app, Some(pid.as_str()), "activity"),
        TrayMenuAction::Launch(pid) => spawn_session_action(app, &pid, |app, pid| {
            if let Ok(profile) = ProfileStore::from_default_paths().and_then(|s| s.get(&pid)) {
                let _ = app.state::<SessionManager>().launch_sandboxed(&app, profile);
            }
        }),
        TrayMenuAction::Disable(pid) => spawn_session_action(app, &pid, |app, pid| {
            let _ = app.state::<SessionManager>().restart_unprotected(&app, &pid);
        }),
        TrayMenuAction::Reenable(pid) => spawn_session_action(app, &pid, |app, pid| {
            let mgr = app.state::<SessionManager>();
            let _ = mgr.stop_session(&app, &pid);
            if let Ok(profile) = ProfileStore::from_default_paths().and_then(|s| s.get(&pid)) {
                let _ = mgr.launch_sandboxed(&app, profile);
            }
        }),
        TrayMenuAction::Close(pid) => spawn_session_action(app, &pid, |app, pid| {
            let _ = app.state::<SessionManager>().stop_session(&app, &pid);
        }),
        TrayMenuAction::Focus(pid) => spawn_session_action(app, &pid, |app, pid| focus_session_app(&app, &pid)),
        TrayMenuAction::Preset(pid, preset_id) => {
            let app_c = app.clone();
            std::thread::spawn(move || {
                let mgr = app_c.state::<SessionManager>();
                let seccomp = crate::sidecar::resolve_seccomp_path(&app_c);
                if let Ok(store) = ProfileStore::from_default_paths() {
                    if let Ok(existing) = store.get(&pid) {
                        // Apply before stopping: a failed apply must not kill
                        // the running app.
                        match store.apply_preset(&pid, existing.category, &preset_id, seccomp.as_deref()) {
                            Ok(updated) => {
                                let _ = app_c.emit("sandbox-it://profile-updated", &updated);
                                let _ = mgr.restart_session(&app_c, &pid);
                            }
                            Err(e) => eprintln!("sandbox-it: preset switch failed: {e}"),
                        }
                    }
                }
            });
        }
        TrayMenuAction::Unknown => {}
    }
}

pub fn init_tray(app: &AppHandle) -> Result<(), String> {
    let accent = crate::theme::theme_logo_accent(&crate::settings::load_settings().theme_mode);
    let (rgba, w, h) = render_tray_icon_rgba_with_accent(TrayState::Idle, accent, update_menu_label().is_some());
    let icon = Image::new_owned(rgba, w, h);

    let manager = app.state::<SessionManager>();
    let sessions = manager.list_sessions();
    let profiles = crate::profiles::store::cached_profiles();
    let cats = list_categories();
    let menu = build_tray_menu(app, &sessions, &profiles, &cats)?;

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
/// Per-tray cache: last rendered icon bytes + the counter menu items. `setImage`
/// during the menu's nested tracking loop dismisses an open menu, so syncs skip
/// `set_icon` when the icon is unchanged; burst syncs update the counter items in
/// place instead of rebuilding the menu (which also dismisses an open menu).
#[derive(Default)]
struct TrayCache {
    icon_key: Option<(String, TrayState)>,
    allowed_item: Option<MenuItem<tauri::Wry>>,
    blocked_item: Option<MenuItem<tauri::Wry>>,
}
static LAST_APP_TRAYS: OnceLock<Mutex<HashMap<String, TrayCache>>> = OnceLock::new();
#[derive(PartialEq, Eq)]
struct SessionMenuKey {
    profile_id: String,
    mode: SessionMode,
    preset_id: String,
    blocked_count: usize,
}

#[derive(PartialEq, Eq)]
struct GlobalMenuKey {
    sessions: Vec<SessionMenuKey>,
    idle_profiles: Vec<(String, String)>,
    update: Option<String>,
}

/// Cached state of the global tray icon so unchanged refreshes skip rendering
/// and native menu rebuilds during blocked-event bursts.
#[derive(Default)]
struct GlobalTrayCache {
    icon_key: Option<(TrayState, Option<[u8; 3]>, bool)>,
    menu_key: Option<GlobalMenuKey>,
}
static LAST_GLOBAL_TRAY: OnceLock<Mutex<GlobalTrayCache>> = OnceLock::new();
/// Serializes syncs from settings saves, session lifecycle, and activity bursts —
/// interleaved create/remove could leave the tray set inconsistent.
static APP_SYNC_LOCK: Mutex<()> = Mutex::new(());

fn reap_app_trays(app: &AppHandle, registry: &Mutex<HashSet<String>>, keep: Option<&HashSet<String>>) {
    let cache = LAST_APP_TRAYS.get_or_init(Default::default);
    let mut reg = registry.lock().unwrap();
    for id in reg.iter().cloned().collect::<Vec<_>>() {
        if !keep.is_some_and(|k| k.contains(&id)) {
            let _ = app.remove_tray_by_id(&id);
            reg.remove(&id);
            cache.lock().unwrap().remove(&id);
        }
    }
}

/// Update one field of the per-tray cache entry, creating the entry if absent.
fn touch_tray_cache(cache: &Mutex<HashMap<String, TrayCache>>, tray_id: &str, f: impl FnOnce(&mut TrayCache)) {
    let mut c = cache.lock().unwrap();
    match c.get_mut(tray_id) {
        Some(entry) => f(entry),
        None => {
            let mut entry = TrayCache::default();
            f(&mut entry);
            c.insert(tray_id.to_string(), entry);
        }
    }
}

/// Whether a sync rebuilds each per-app menu or refreshes counts in place.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TraySync {
    /// Lifecycle/settings sync: rebuild menus (a new tray always gets one).
    Rebuild,
    /// Activity burst: update the stored count item in place — rebuilding the
    /// menu while its tracking loop runs dismisses an open menu.
    InPlace,
}

/// Keeps per-session tray icons in sync with the session list: one icon per
/// running app (app icon + shield badge) replaces the global icon while
/// `per_app_tray_icons` is on and ≥1 app runs; the global icon returns when
/// the toggle is off or the last app exits. Unthrottled — stop+relaunch
/// sequences must not desync; blocked-event bursts use sync_app_trays_throttled.
pub fn sync_app_trays(app: &AppHandle) {
    sync_app_trays_with(app, TraySync::Rebuild);
}

fn sync_app_trays_burst(app: &AppHandle) {
    sync_app_trays_with(app, TraySync::InPlace);
}

fn sync_app_trays_with(app: &AppHandle, sync: TraySync) {
    let _serial = APP_SYNC_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(global): Option<TrayIcon<tauri::Wry>> = app.tray_by_id(TRAY_ID) else {
        return;
    };
    let registry = APP_TRAY_IDS.get_or_init(Default::default);
    let enabled = crate::settings::load_settings().per_app_tray_icons;
    let manager = app.state::<SessionManager>();
    let sessions = manager.list_sessions();

    // Toggle off or no running apps: remove every per-app tray and bring the
    // global icon back — rebuilt unthrottled so it never shows stale state.
    if !enabled || sessions.is_empty() {
        reap_app_trays(app, registry, None);
        let _ = global.set_visible(true);
        refresh_tray_inner(app, sync == TraySync::Rebuild);
        return;
    }

    let profiles = crate::profiles::store::cached_profiles();
    let cats = list_categories();
    let cache = LAST_APP_TRAYS.get_or_init(Default::default);

    let mut live: HashSet<String> = HashSet::new();
    for session in &sessions {
        let tray_id = format!("app-tray-{}", session.profile_id);
        live.insert(tray_id.clone());
        let profile = profiles.iter().find(|p| p.id == session.profile_id);
        // No explicit icon → resolve by profile name (the app's usual icon
        // lookup); unresolvable → shield-only badge.
        let icon_name = match profile {
            Some(p) => p.icon.as_deref().unwrap_or(&p.name).to_string(),
            None => session.profile_name.clone(),
        };
        let state = session_tray_state(session, session.preset_id.as_str(), &profiles, &cats);
        let icon_key = (icon_name.clone(), state);
        let tray = app.tray_by_id(&tray_id);
        let needs_icon = tray.is_none()
            || !cache
                .lock()
                .unwrap()
                .get(&tray_id)
                .is_some_and(|c| c.icon_key.as_ref() == Some(&icon_key));
        let icon = if needs_icon {
            let app_png = crate::icons::resolve_app_icon_png(&icon_name);
            let (rgba, w, h) = render_app_tray_icon(app_png.as_deref(), state);
            Some(Image::new_owned(rgba, w, h))
        } else {
            None
        };
        let counts = manager.activity_counts(&session.profile_id);
        let menu;
        if tray.is_none() || sync == TraySync::Rebuild {
            match build_app_tray_menu(app, session, counts, profile, &cats) {
                Ok(built) => {
                    let AppTrayMenu {
                        menu: m,
                        allowed_item,
                        blocked_item,
                    } = built;
                    touch_tray_cache(cache, &tray_id, |c| {
                        c.allowed_item = Some(allowed_item);
                        c.blocked_item = Some(blocked_item);
                    });
                    menu = Some(m);
                }
                Err(e) => {
                    eprintln!("sandbox-it: per-app menu build failed for {tray_id}: {e}");
                    touch_tray_cache(cache, &tray_id, |c| {
                        c.allowed_item = None;
                        c.blocked_item = None;
                    });
                    menu = None;
                }
            }
        } else {
            // Burst sync: update the counters in place. Rebuilding the menu
            // mid-tracking would dismiss an open menu.
            menu = None;
            let items = cache
                .lock()
                .unwrap()
                .get(&tray_id)
                .map(|c| (c.allowed_item.clone(), c.blocked_item.clone()));
            if let Some((allowed, blocked)) = items {
                if let Some(item) = allowed {
                    let _ = item.set_text(format!("{} allowed", counts.0));
                }
                if let Some(item) = blocked {
                    let _ = item.set_text(format!("{} blocked", counts.1));
                }
            }
        }

        if let Some(tray) = tray {
            // Re-setting an unchanged icon re-draws the status item; during
            // the menu's tracking loop that dismisses the open menu.
            if let Some(icon) = icon {
                if let Err(e) = tray.set_icon(Some(icon)) {
                    eprintln!("sandbox-it: per-app tray update failed for {tray_id}: {e}");
                } else {
                    touch_tray_cache(cache, &tray_id, |c| c.icon_key = Some(icon_key));
                }
            }
            if let Some(menu) = menu {
                if let Err(e) = tray.set_menu(Some(menu)) {
                    eprintln!("sandbox-it: per-app tray menu update failed for {tray_id}: {e}");
                }
            }
        } else {
            // No per-tray on_menu_event: Tauri dispatches every menu event
            // to all global listeners, so init_tray's single handler runs
            // each action exactly once instead of once per registered tray.
            let mut builder = TrayIconBuilder::with_id(&tray_id)
                .icon(icon.expect("new tray always renders icon"))
                .tooltip(format!("{} — Sandbox-It", session.profile_name));
            if let Some(menu) = menu {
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
            if let Err(e) = builder.build(app) {
                eprintln!("sandbox-it: per-app tray build failed for {tray_id}: {e}");
            } else {
                touch_tray_cache(cache, &tray_id, |c| c.icon_key = Some(icon_key));
            }
        }
    }

    reap_app_trays(app, registry, Some(&live));
    registry.lock().unwrap().extend(live.iter().cloned());
    let _ = global.set_visible(false);
}

static LAST_APP_SYNC: OnceLock<Mutex<Instant>> = OnceLock::new();
static APP_SYNC_TRAILING: OnceLock<Mutex<bool>> = OnceLock::new();

/// Trailing-sync wait inside the throttle window; `None` means the window
/// has passed and the sync runs now.
fn trailing_wait(elapsed: Duration, window: Duration) -> Option<Duration> {
    window.checked_sub(elapsed)
}

/// [sync_app_trays] with a 250 ms throttle for high-frequency activity events
/// (a looping app can emit blocked events in bursts). Leading edge runs now;
/// a trailing sync guarantees the latest state lands after a burst — sync is
/// state-based, so one pending trailing call suffices. Lifecycle changes use
/// the unthrottled path so stop+relaunch never desync.
pub fn sync_app_trays_throttled(app: &AppHandle) {
    const WINDOW: Duration = Duration::from_millis(250);
    let last = LAST_APP_SYNC.get_or_init(|| Mutex::new(Instant::now() - Duration::from_secs(1)));
    let remaining = {
        let mut guard = last.lock().unwrap();
        match trailing_wait(guard.elapsed(), WINDOW) {
            Some(r) => r,
            None => {
                *guard = Instant::now();
                drop(guard);
                sync_app_trays_burst(app);
                return;
            }
        }
    };
    let trailing = APP_SYNC_TRAILING.get_or_init(Default::default);
    {
        let mut queued = trailing.lock().unwrap();
        if *queued {
            return; // A trailing sync is already queued.
        }
        *queued = true;
    }
    let app_c = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(remaining);
        *trailing.lock().unwrap() = false;
        *last.lock().unwrap() = Instant::now();
        sync_app_trays_burst(&app_c);
    });
}

fn refresh_tray_inner(app: &AppHandle, force_menu: bool) {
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
    let profiles = crate::profiles::store::cached_profiles();
    let cats = list_categories();

    let state = compute_tray_state(&sessions, &profiles, &cats);
    let idle_profiles = if sessions.is_empty() {
        profiles
            .iter()
            .take(8)
            .map(|p| (p.id.clone(), p.name.clone()))
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let menu_key = GlobalMenuKey {
        sessions: sessions
            .iter()
            .map(|s| SessionMenuKey {
                profile_id: s.profile_id.clone(),
                mode: s.mode,
                preset_id: s.preset_id.clone(),
                blocked_count: s.blocked_count,
            })
            .collect(),
        idle_profiles,
        update: update_menu_label(),
    };

    let accent = crate::theme::theme_logo_accent(&crate::settings::load_settings().theme_mode);
    let update_badge = menu_key.update.is_some();
    let icon_key = (state, accent, update_badge);
    let global_cache = LAST_GLOBAL_TRAY.get_or_init(Default::default);
    let (needs_icon, needs_menu) = {
        let guard = global_cache.lock().unwrap();
        (
            guard.icon_key != Some(icon_key),
            force_menu || guard.menu_key.as_ref() != Some(&menu_key),
        )
    };

    if needs_icon {
        let (rgba, w, h) = render_tray_icon_rgba_with_accent(state, accent, update_badge);
        if tray.set_icon(Some(Image::new_owned(rgba, w, h))).is_ok() {
            global_cache.lock().unwrap().icon_key = Some(icon_key);
        }
    }

    if needs_menu {
        if let Ok(menu) = build_tray_menu(app, &sessions, &profiles, &cats) {
            if tray.set_menu(Some(menu)).is_ok() {
                global_cache.lock().unwrap().menu_key = Some(menu_key);
            }
        }
    }
}

/// Refresh the global tray after an update-state change (badge + menu item).
pub fn refresh_for_update(app: &AppHandle) {
    refresh_tray_inner(app, false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::presets::list_categories;
    use crate::profiles::schema::{
        AppCategory, AppTarget, AppType, FilesystemConfig, LauncherState, NetworkConfig,
        SandboxRuntimeConfig,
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
            backends: vec![],
            own_data_dirs: vec![],
            own_data_dirs_resolved: vec![],
            use_host_app_data: false,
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
        }
    }

    #[test]
    fn test_compute_tray_state_priority_order() {
        let cats = list_categories();
        let profiles = vec![
            mk_profile("audacity", AppCategory::AudioProduction, "offline-studio", false),
            mk_profile("firefox", AppCategory::WebBrowser, "safe-browsing", false),
        ];

        assert_eq!(compute_tray_state(&[], &profiles, &cats), TrayState::Idle);

        let strict_session = vec![mk_session("audacity", "offline-studio", SessionMode::Sandboxed, 0)];
        assert_eq!(
            compute_tray_state(&strict_session, &profiles, &cats),
            TrayState::Strict
        );

        let balanced_session = vec![mk_session("firefox", "safe-browsing", SessionMode::Sandboxed, 0)];
        assert_eq!(
            compute_tray_state(&balanced_session, &profiles, &cats),
            TrayState::Balanced
        );

        let attention_session = vec![mk_session("audacity", "offline-studio", SessionMode::Sandboxed, 2)];
        assert_eq!(
            compute_tray_state(&attention_session, &profiles, &cats),
            TrayState::Attention
        );

        let bypassed_session = vec![mk_session("audacity", "offline-studio", SessionMode::Bypassed, 0)];
        assert_eq!(
            compute_tray_state(&bypassed_session, &profiles, &cats),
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
            session_tray_state(&mk_session("audacity", "offline-studio", SessionMode::Sandboxed, 0), "offline-studio", &profiles, &cats),
            TrayState::Strict
        );
        assert_eq!(
            session_tray_state(&mk_session("firefox", "safe-browsing", SessionMode::Sandboxed, 0), "safe-browsing", &profiles, &cats),
            TrayState::Balanced
        );
        assert_eq!(
            session_tray_state(&mk_session("custom-app", "safe-browsing", SessionMode::Sandboxed, 0), "safe-browsing", &profiles, &cats),
            TrayState::Balanced
        );
        assert_eq!(
            session_tray_state(&mk_session("audacity", "offline-studio", SessionMode::Sandboxed, 3), "offline-studio", &profiles, &cats),
            TrayState::Attention
        );
        let mut asked = mk_session("audacity", "offline-studio", SessionMode::Sandboxed, 0);
        asked.blocked_count = 2;
        assert_eq!(
            session_tray_state(&asked, "offline-studio", &profiles, &cats),
            TrayState::Attention
        );
        assert_eq!(
            session_tray_state(&mk_session("audacity", "offline-studio", SessionMode::Bypassed, 0), "offline-studio", &profiles, &cats),
            TrayState::Bypassed
        );
    }

    #[test]
    fn test_other_sessions_blocked_counts_in_menu() {
        let clean = mk_session("firefox", "safe-browsing", SessionMode::Sandboxed, 0);
        let blocked = mk_session("audacity", "offline-studio", SessionMode::Sandboxed, 3);
        assert_eq!(
            other_sessions_submenu_label(std::slice::from_ref(&clean)),
            "Other Running Apps (1)"
        );
        assert_eq!(
            other_sessions_submenu_label(&[clean.clone(), blocked.clone()]),
            "Other Running Apps (2 · 3 blocked)"
        );
        assert_eq!(
            other_session_menu_item(&clean),
            ("open-app:firefox".to_string(), "firefox — safe-browsing".to_string())
        );
        assert_eq!(
            other_session_menu_item(&blocked),
            (
                "open-activity:audacity".to_string(),
                "audacity — offline-studio (3 blocked)".to_string()
            )
        );
    }

    #[test]
    fn test_tray_quit_available() {
        assert!(tray_quit_available(0));
        assert!(!tray_quit_available(1));
    }

    #[test]
    fn test_tray_quit_label() {
        for app_tray in [false, true] {
            for available in [false, true] {
                let label = tray_quit_label(app_tray, available);
                assert!(!label.contains("keeps running apps alive"), "{label}");
            }
        }
        assert_eq!(tray_quit_label(false, true), "Quit Tray");
        assert_eq!(tray_quit_label(false, false), "Quit Tray (stop running apps first)");
        assert_eq!(tray_quit_label(true, true), "Quit Sandbox-It");
        assert_eq!(tray_quit_label(true, false), "Quit Sandbox-It (stop running apps first)");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn test_parse_sni_host_registered() {
        assert_eq!(parse_sni_host_registered("b true\n", "", true), Some(true));
        assert_eq!(parse_sni_host_registered("b false\n", "", true), Some(false));
        assert_eq!(
            parse_sni_host_registered("   variant       boolean true\n", "", true),
            Some(true)
        );
        assert_eq!(
            parse_sni_host_registered("   variant       boolean false\n", "", true),
            Some(false)
        );
        assert_eq!(
            parse_sni_host_registered("", "Error org.freedesktop.DBus.Error.ServiceUnknown: missing", false),
            Some(false)
        );
        assert_eq!(
            parse_sni_host_registered("", "Error org.freedesktop.DBus.Error.NameHasNoOwner", false),
            Some(false)
        );
        assert_eq!(parse_sni_host_registered("", "command not found", false), None);
    }

    #[test]
    fn test_parse_tray_menu_ids() {
        assert_eq!(parse_tray_menu_id("open-main"), TrayMenuAction::OpenMain);
        assert_eq!(parse_tray_menu_id("quit-tray"), TrayMenuAction::Quit);
        assert_eq!(parse_tray_menu_id("open-app:firefox"), TrayMenuAction::OpenApp("firefox".into()));
        assert_eq!(parse_tray_menu_id("open-activity:firefox"), TrayMenuAction::OpenActivity("firefox".into()));
        assert_eq!(parse_tray_menu_id("open-prompts:firefox"), TrayMenuAction::Unknown);
        assert_eq!(parse_tray_menu_id("launch:firefox"), TrayMenuAction::Launch("firefox".into()));
        assert_eq!(parse_tray_menu_id("disable:firefox"), TrayMenuAction::Disable("firefox".into()));
        assert_eq!(parse_tray_menu_id("reenable:firefox"), TrayMenuAction::Reenable("firefox".into()));
        assert_eq!(parse_tray_menu_id("close:firefox"), TrayMenuAction::Close("firefox".into()));
        assert_eq!(parse_tray_menu_id("focus:firefox"), TrayMenuAction::Focus("firefox".into()));
        assert_eq!(
            parse_tray_menu_id("preset:firefox:safe-browsing"),
            TrayMenuAction::Preset("firefox".into(), "safe-browsing".into())
        );
        // Malformed and non-action ids are ignored, never guessed at.
        assert_eq!(parse_tray_menu_id("preset:firefox"), TrayMenuAction::Unknown);
        assert_eq!(parse_tray_menu_id("app_header"), TrayMenuAction::Unknown);
        assert_eq!(parse_tray_menu_id(""), TrayMenuAction::Unknown);
    }

    #[test]
    fn test_trailing_wait_polarity() {
        let window = Duration::from_millis(250);
        // Inside the window: wait the remaining time.
        assert_eq!(
            trailing_wait(Duration::from_millis(100), window),
            Some(Duration::from_millis(150))
        );
        // Exactly at the window edge: wait zero (effectively now).
        assert_eq!(trailing_wait(Duration::from_millis(250), window), Some(Duration::ZERO));
        // Past the window: run now.
        assert_eq!(trailing_wait(Duration::from_secs(10), window), None);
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
            // Top-left corner stays transparent outside the Isometric Vault hex
            assert_eq!(rgba[3], 0, "top-left corner should be transparent");
            rendered.push(rgba);
        }
        // Center pixel is hollow on Idle, filled on Attention, empty on Bypassed
        let center = (16 * 32 + 16) * 4;
        assert_eq!(rendered[0][center + 3], 0, "Idle center should be hollow");
        assert!(rendered[3][center + 3] > 0, "Attention center should be solid");
        assert_eq!(rendered[4][center + 3], 0, "Bypassed center should be empty");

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

    #[test]
    fn test_render_tray_icon_rgba_with_accent_colors_center_box() {
        let (rgba, w, h) = render_tray_icon_rgba_with_accent(TrayState::Idle, Some([238, 127, 0]), false);
        assert_eq!((w, h), (32, 32));
        // Center-right pixel inside the cube should carry the orange accent.
        let center_idx = (17 * 32 + 17) * 4;
        assert_eq!(&rgba[center_idx..center_idx + 4], &[238, 127, 0, 255]);
        // Outer hexagon ring pixel should stay neutral VAULT_FG.
        let outer_idx = (16 * 32 + 6) * 4;
        assert_eq!(&rgba[outer_idx..outer_idx + 3], &VAULT_FG[..3]);
        assert!(rgba[outer_idx + 3] > 0);
    }

    #[test]
    fn test_update_menu_id_and_badge_pixel() {
        assert_eq!(parse_tray_menu_id("update-start"), TrayMenuAction::Update);
        // Badge dot sits top-right (25.5, 6.5); pixel (25, 6) is inside it.
        let idx = (6 * 32 + 25) * 4 + 3;
        let (badge, _, _) = render_tray_icon_rgba_with_accent(TrayState::Idle, None, true);
        assert!(badge[idx] > 0, "update badge pixel should be painted");
        let (plain, _, _) = render_tray_icon_rgba_with_accent(TrayState::Idle, None, false);
        assert_eq!(plain[idx], 0, "no badge when update_badge is false");
    }
}
