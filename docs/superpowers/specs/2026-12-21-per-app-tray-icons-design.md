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
  `show_menu_on_left_click(false)` (tray-icon macos `on_tray_click`). Multiple tray icons =
  multiple `TrayIconBuilder::with_id` entries — supported on both.
- `refresh_tray_inner()` (throttled 250ms) re-renders the global icon; per-app sync
  (`sync_app_trays`) is driven directly by session changes via
  `emit_sessions_and_refresh_trays` — the natural sync point (unthrottled).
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
  in icons.rs; no TCC prompt) to get the inner app's bundle id, then `open -b <bundle>` —
  wrappers (bwrap/sandbox-exec) aren't GUI apps, so the inner app wins over them. Known
  limit: among matched descendants the first in `runningApplications` order wins, so a
  helper with its own bundle id could match first (low risk; the main app registers first).
  **Reopen, not just
  activate:** after the user closes the window (app stays running, icon persists), plain
  AppleScript `activate` / `activateWithOptions` leave it windowless; `open -b` sends the
  LaunchServices reopen that restores the window (verified: Zed 0→1 onscreen, single
  instance). Caveat: `open -b` on an app that already has a window still sends a reopen;
  apps without reopen handling could open a second window — verified only on Zed. Untracked/CLI apps → empty bundle id → silent no-op. Linux: xdotool/wmctrl
  best-effort over descendant pids (X11 + WSLg XWayland; native Wayland can't be focused
  externally — silent no-op). **No close→reopen on X11:** closing a window destroys it, so
  there is nothing to re-activate — the macOS LaunchServices reopen has no generic X11
  equivalent, and a windowless running app is a silent no-op. The tray's other behaviors
  (menu, counts, icon, title row) are platform-agnostic and behave the same on Linux.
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
- `activity.rs`: `outcome_sums(profile_id)` → (allowed, blocked) summed counts across
  all kinds, exposed via `SessionManager::activity_counts`. Matches the Activity tab
  badge (which reduces entry counts by outcome); the earlier network-only counts
  diverged from it (e.g. 1 vs 356 blocked for Chrome).
- `icons.rs`: no new resolution logic — tray helper decodes the PNG data URL
  (`resolve_app_icon` output); SVG data URL → shield-only fallback icon.
- `Cargo.toml`: add `image` crate (png feature, no other features) for decode + scale.
- `tray.rs`:
  - `sync_app_trays(app)`: called from `emit_sessions_and_refresh_trays` (+ settings
    change, init, clear_activity). Toggle on: per-session tray id
    `app-tray-<profile-id>`; create/update icon+menu per session, remove stale ones,
    hide global. Toggle off or 0 sessions: remove per-app icons, show global.
  - Icon composite: 32×32 — scaled app icon, shield (existing `inside_shield` geometry)
    ~14px in the lower-right with a dark outline for contrast on any icon, state-colored
    dot inside the shield (green Strict / blue Balanced / amber Attention / red Bypassed,
    reusing the existing palette).
  - Per-app menu: disabled "Sandbox-It" title row above the app header; disabled header
    `Name — preset label` (or "Unprotected"); disabled counter rows `N allowed` and
    `N blocked`; `View Activity` row (clickable → Activity tab, so hiding the global icon
    keeps its View-Activity entry); prompts line when pending > 0 (→ Prompts tab);
    `Open settings…` (→ Overview tab); `Focus window`; preset-switch submenu and
    disable/re-enable (reuse existing handlers); `Quit Sandbox-It (keeps apps running)`.
  - macOS: per-app trays use `show_menu_on_left_click(false)` + `on_tray_icon_event`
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
- **Menu must survive a right-click:** burst-syncs rebuild the menu, which dismisses an
  open menu instantly. Fix: burst-syncs use `TraySync::InPlace` (skip the rebuild); live
  counts stay current by updating the stored counter `MenuItem`s in place with `set_text`
  (Arc-based, thread-safe, doesn't dismiss). Icon dedup + stored counter items live in one
  `TrayCache` per tray (`LAST_APP_TRAYS`), wired into create/reap. Known limits: (a) this
  covers same-state ticks; the first blocked event that flips the state dot still re-sets
  the icon and dismisses an open menu (inherent — an open menu can't be detected from the
  tray); (b) whether the in-place count update is *visible* while the menu is open depends
  on the main queue draining inside the menu's tracking loop — unverified; at worst it
  lands when the menu closes.

## What's left to the builder

- Exact shield/dot pixel geometry and scale factor (visual check on both platforms).
- API name: `show_menu_on_left_click` is current; `menu_on_left_click` is deprecated
  (since tauri 2.2.0). Code uses the former.
- Fallback icon when the app icon can't be resolved: shield-only (recommended).

## Tests

- `allowed_count` unit test; icon composite dimension/validity test (extends the
  existing tray icon test); per-app menu id parsing; settings frontend tests for the
  new key. Manual: macOS left/right click; Linux menu + Focus window (WSLg).