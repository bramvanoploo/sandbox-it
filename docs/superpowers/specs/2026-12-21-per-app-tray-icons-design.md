# Per-app tray icons — design

Date: 2026-12-21
Status: draft for builder check

## Intent

Sandbox-It currently shows one global tray icon whose shield state reflects the first
running session. The user wants, per running sandboxed app, its own tray icon: the app's
own icon with Sandbox-It's small shield badge in the lower-right corner. Right-clicking
an app's icon opens a menu for that app (settings page, close app, preset, event counts);
left-clicking focuses the app's window. A settings toggle controls the feature.

Why: at-a-glance per-app status without opening the GUI, and direct access to each
running app's sandbox config and events from the tray.

## Goals

- Toggle in Settings: `per_app_tray_icons` (bool, default false = today's behavior).
- When enabled and ≥1 session is running: one tray icon per session (app icon + shield
  badge, state-colored), global icon hidden. When the last session ends: per-app icons
  removed, global icon visible again. ("Replace while running" — user's choice.)
- Per-app menu: preset, allowed/blocked event counts, open settings page (existing
  instance, navigate — `focus_and_navigate` already does this), close the app, plus the
  preset-switch and disable/re-enable actions the global tray has today (so hiding the
  global icon doesn't lose functionality), and "Quit Sandbox-It (keeps apps alive)".
- Left-click focuses the app's window where the platform allows it.

## Non-goals / anti-goals

- No new tray backend (`linux-ksni` stays off).
- No icons for idle apps; no Windows support (out of scope per repo).
- No badge/icon customization UI.

## Constraints found in the code

- Tray stack: Tauri 2.13.1 → tray-icon 0.27.0. Linux backend is gtk/libappindicator
  (menu opens on click, **no click events**). macOS emits real Click events and honors
  `menu_on_left_click(false)` (tray-icon macos `on_tray_click`). Multiple tray icons =
  multiple `TrayIconBuilder::with_id` entries — supported on both.
- `refresh_tray()` (throttled 250ms) is already called from every session change via
  `emit_sessions_and_refresh_tray` — the natural sync point.
- Icons: `resolve_app_icon(name)` returns a cached data URL — PNG on both platforms
  (macOS `.icns` embedded PNG / NSWorkspace JXA render; Linux theme PNG). Linux can
  resolve SVG-only icons, which can't be rasterized without a new dependency.
- `SessionSummary` has pid, preset_id, blocked_count, pending_ask_count; ActivityStore
  tracks Allowed outcomes (`network_allowed` events) — "allowed" count = network events
  allowed by rules, not all permitted actions.
- **The session pid is the sidecar's, not the app's** (`sessions.rs` stores the sidecar
  child's pid; the `ready` event's pid is the sandbox wrapper's — bwrap/sandbox-exec —
  not the GUI app). Focus must resolve the app process at click time by walking the
  sidecar's descendants (escape.rs already has the process-tree helpers). macOS: match
  descendants against `NSWorkspace.runningApplications()` (JXA osascript, already used
  in icons.rs; no TCC prompt) and activate the GUI app — this naturally picks the inner
  app over any wrapper ancestor. Linux: xdotool/wmctrl best-effort over descendant pids
  (X11 + WSLg XWayland; native Wayland can't be focused externally — silent no-op).
- Per-app icons exist only while the GUI process lives (they belong to it). Window
  hidden via close-to-tray → `focus_and_navigate` shows it. Launcher apps bridge into
  GUI sessions when the daemon socket is alive, so they get icons too.

## Approaches considered

1. **Replace global while running** (chosen, user): tray shows exactly the running apps;
   global returns when idle. Trade-off: extra show/hide logic; loses idle launch menu
   while apps run (acceptable — apps are running anyway).
2. Always coexist: least code, N+1 icons, redundant global state. Rejected.
3. Replace entirely: loses the idle entry point. Rejected.

Backend choice: keep gtk/libappindicator. Switching to `linux-ksni` would emit Click on
activate, but SNI hosts decide menu-vs-activate differently per DE — untestable here and
it would change the existing global tray's behavior too. Consequence: **on Linux
left-click opens the menu** (native behavior); focusing the app is a menu item
("Focus window", best-effort). On macOS left-click focuses the app, right-click opens
the menu.

## How it gets made

- `settings.rs`: add `per_app_tray_icons` to `AppSettings` (default false);
  `set_app_settings` triggers a tray re-sync when the flag changes.
- `activity.rs`: `allowed_count(profile_id)` mirroring `blocked_count`.
- `icons.rs`: no new resolution logic — tray helper decodes the PNG data URL
  (`resolve_app_icon` output); SVG data URL → shield-only fallback icon.
- `Cargo.toml`: add `image` crate (png feature, no other features) for decode + scale.
- `tray.rs`:
  - `sync_app_trays(app)`: called from `refresh_tray`. Toggle on: per-session tray id
    `app-tray-<profile-id>`; create/update icon+menu per session, remove stale ones,
    hide global. Toggle off or 0 sessions: remove per-app icons, show global.
  - Icon composite: 32×32 — scaled app icon, shield (existing `inside_shield` geometry)
    ~14px in the lower-right with a dark outline for contrast on any icon, state-colored
    dot inside the shield (green Strict / blue Balanced / amber Attention / red Bypassed,
    reusing the existing palette).
  - Per-app menu: disabled header `Name — preset label` (or "Unprotected"); disabled
    counts line `N allowed · N blocked`; prompts line when pending > 0 (→ Prompts tab);
    `Open settings…` (→ Overview tab); `Focus window`; preset-switch submenu and
    disable/re-enable (reuse existing handlers); `Quit Sandbox-It (keeps apps running)`.
  - macOS: per-app trays use `menu_on_left_click(false)` + `on_tray_icon_event`
    Click(Left) → focus pid via JXA osascript; right-click menu as usual.
  - Linux: default click behavior; `Focus window` item runs xdotool, then wmctrl,
    silently no-op if neither works. Uptime line ("running 2h 13m") is a builder call —
    cheap from `started_at`, drop it if the menu gets long.
- Frontend: `per_app_tray_icons` in `src/lib/settings.ts` + defaults +
  `SettingsPage.svelte` Switch (same pattern as `close_to_tray`); store is generic, no
  change beyond types. Tests follow the existing settings test patterns.
- CLI/TUI sessions get icons too (uniform); focus no-ops when there's no window.
- Count line definition (settled): both numbers filtered to `kind == Network` —
  network_allowed vs network violations. Synthetic session entries (config_updated /
  config_error) don't belong on this line. `SessionSummary.blocked_count` and the tray
  state logic stay untouched.
- Freshness (decided): no tray refresh on `network_allowed` — those fire per allowed
  connection and would churn the tray continuously. Counts update whenever the tray
  already syncs (session changes, blocked events, asks); the Activity tab remains the
  live view.
- Builder traps noted: `refresh_tray`'s 250 ms throttle drops rapid successive calls, so
  stop+relaunch sequences can desync per-app icons — per-app sync runs unthrottled
  directly from `emit_sessions_and_refresh_tray` (it's driven by session changes, which
  are rare), throttle stays for the global icon re-render. Dynamic tray
  creation/removal threading needs verification on both platforms.

## What's left to the builder

- Exact shield/dot pixel geometry and scale factor (visual check on both platforms).
- Whether `menu_on_left_click` vs `show_menu_on_left_click` is the current API name
  (both exist in tray-icon 0.27.0).
- Fallback icon when the app icon can't be resolved: shield-only (recommended).

## Tests

- `allowed_count` unit test; icon composite dimension/validity test (extends the
  existing tray icon test); per-app menu id parsing; settings frontend tests for the
  new key. Manual: macOS left/right click; Linux menu + Focus window (WSLg).