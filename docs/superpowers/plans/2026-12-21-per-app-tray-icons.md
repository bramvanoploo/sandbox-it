# Per-app tray icons implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** One tray icon per running sandboxed app (app icon + shield badge) with a per-app menu, gated by a settings toggle; the global tray icon returns when no app runs.

**Architecture:** Extend the existing `tray.rs` with a sync pass that creates/removes per-session `TrayIcon`s alongside the global one. Icons are composited from the existing icon cache (PNG data URLs) via the `image` crate; menu data comes from `SessionManager`/`ActivityStore`. Focus resolves the app process by walking the sidecar's descendants at click time.

**Tech Stack:** Tauri 2.13.1 (tray-icon 0.27.0), Rust, Svelte 5 + shadcn-svelte, vitest.

**Spec:** `docs/superpowers/specs/2026-12-21-per-app-tray-icons-design.md`

## Global Constraints

- Linux tray backend stays gtk/libappindicator; do NOT enable the `linux-ksni` feature. On Linux left-click opens the menu (unsupported flag); focus is a menu item there.
- Only new dependency: `image = { version = "0.2", default-features = false, features = ["png"] }`.
- `per_app_tray_icons` defaults to `false` (today's behavior unchanged when off).
- Menu counts are network events only (`kind == Network`); `SessionSummary.blocked_count` and `compute_tray_state` semantics stay untouched.
- Per-app sync runs unthrottled (called from `emit_sessions_and_refresh_tray`); the global `refresh_tray` keeps its 250 ms throttle.
- Platform support: Linux/WSL2/WSLg first, then macOS; no Windows.
- Tests: `cargo test --manifest-path src-tauri/Cargo.toml` and `pnpm test` (vitest).

## Review Focus

- Toggle ON with ≥1 running app → per-app icon appears (app icon + shield), global hidden: Task 5 manual step.
- Last app exits → per-app icons removed, global visible again: Task 5 manual step.
- Rapid stop+relaunch (preset switch from the per-app menu) → icons stay in sync (unthrottled sync): Task 5 manual step.
- Menu counts must exclude synthetic entries (config_updated/config_error): Task 2 unit test.
- SVG-only or unresolvable icon → shield-only badge, no crash: Task 3 unit test.
- Focus on an app without a window (CLI/TUI) → silent no-op: Task 6 manual, best-effort.

---

### Task 1: Settings key `per_app_tray_icons`

**Files:**
- Modify: `src-tauri/src/settings.rs`
- Modify: `src/lib/settings.ts`
- Modify: `src/lib/components/SettingsPage.svelte`
- Test: `src/lib/settings.svelte.test.ts`

**Interfaces:**
- Consumes: nothing.
- Produces: `AppSettings.per_app_tray_icons: bool` (Rust field + TS field + `DEFAULT_APP_SETTINGS` entry); `set_app_settings` keeps its current signature for now (Task 5 changes it).

- [ ] **Step 1: Update the failing Rust round-trip test** — add `per_app_tray_icons: true` to the `AppSettings` literal in `round_trip_preserves_all_fields` and assert it round-trips. It won't compile until the field exists.

Run: `cargo test --manifest-path src-tauri/Cargo.toml settings`
Expected: FAIL (missing field).

- [ ] **Step 2: Add the field** — `pub per_app_tray_icons: bool` in `AppSettings`, `false` in `Default`. serde `#[serde(default)]` already covers old config files.

- [ ] **Step 3: Run tests** — `cargo test --manifest-path src-tauri/Cargo.toml settings` → PASS.

- [ ] **Step 4: Update the failing frontend fixtures** — in `settings.svelte.test.ts`, the two `toEqual` fixtures (init test and setAppSetting test) enumerate every field; add `per_app_tray_icons: false` to both. Add `settings.ts` field + default. Add a test: `setAppSetting('per_app_tray_icons', true)` persists the full object with the flag true.

Run: `pnpm vitest run src/lib/settings.svelte.test.ts`
Expected: FAIL until `settings.ts` has the field (type error) / new test red.

- [ ] **Step 5: Implement frontend** — `per_app_tray_icons: boolean` in `AppSettings` interface, `false` in `DEFAULT_APP_SETTINGS`; add a `Switch` block in `SettingsPage.svelte` after "Close to tray": title "Per-app tray icons", description "Show one tray icon per running app (app icon with a shield badge). The main icon returns when all apps exit.", `checked={settingsStore.appSettings.per_app_tray_icons}`, `onchange` → `setAppSetting('per_app_tray_icons', checked)`.

- [ ] **Step 6: Run frontend tests** — `pnpm vitest run src/lib/settings.svelte.test.ts` → PASS.

- [ ] **Step 7: Commit** — `git add src-tauri/src/settings.rs src/lib/settings.ts src/lib/components/SettingsPage.svelte src/lib/settings.svelte.test.ts && git commit -m "feat: per_app_tray_icons setting"`

---

### Task 2: Network event counts

**Files:**
- Modify: `src-tauri/src/activity.rs`
- Modify: `src-tauri/src/sessions.rs`
- Test: `src-tauri/src/activity.rs` (tests module)

**Interfaces:**
- Consumes: existing `ActivityStore` (`entries: HashMap<String, VecDeque<ActivityEntry>>`, `ActivityOutcome`, `ActivityKind`).
- Produces: `ActivityStore::network_allowed_count(&self, profile_id: &str) -> usize`, `ActivityStore::network_blocked_count(&self, profile_id: &str) -> usize` (sum of `count` where outcome matches AND `kind == Network`); `SessionManager::network_event_counts(&self, profile_id: &str) -> (usize, usize)` (allowed, blocked).

- [ ] **Step 1: Write failing test** — build an `ActivityStore`, push one `network_allowed` entry (kind Network, count 2), one `violation` blocked entry (kind Network, count 1), one `config_updated` entry (outcome Allowed, kind Session, count 1). Assert `network_allowed_count == 2`, `network_blocked_count == 1` (synthetic entry excluded from both).

- [ ] **Step 2: Run to verify fail** — `cargo test --manifest-path src-tauri/Cargo.toml network_` → FAIL (methods missing).

- [ ] **Step 3: Implement** — two methods mirroring `blocked_count` (activity.rs:406) with the `kind == Network` predicate; `SessionManager::network_event_counts` locks the store and returns both. Leave `blocked_count` untouched.

- [ ] **Step 4: Run tests** → PASS. Commit: `git add src-tauri/src/activity.rs src-tauri/src/sessions.rs && git commit -m "feat: network allowed/blocked counts"`.

---

### Task 3: Icon pipeline (decode + composite)

**Files:**
- Modify: `src-tauri/Cargo.toml`
- Modify: `src-tauri/src/icons.rs`
- Modify: `src-tauri/src/tray.rs`
- Test: `src-tauri/src/icons.rs`, `src-tauri/src/tray.rs` (tests modules)

**Interfaces:**
- Consumes: `icons::resolve_app_icon(name) -> Option<String>` (private; PNG data URL), `tray::render_tray_icon_rgba(TrayState)`, `inside_shield`, `TrayState` palette.
- Produces: `icons::base64_decode(&str) -> Option<Vec<u8>>`; `icons::resolve_app_icon_png(name: &str) -> Option<Vec<u8>>`; `tray::render_app_tray_icon(app_png: Option<&[u8]>, state: TrayState) -> (Vec<u8>, u32, u32)`.

- [ ] **Step 1: Add dependency** — `image = { version = "0.2", default-features = false, features = ["png"] }` in `[dependencies]`.

- [ ] **Step 2: Failing tests** — (a) `base64_decode` inverse of the existing `base64_known_vectors` inputs; (b) `resolve_app_icon_png` returns `None` for an SVG data URL and `Some(bytes)` for a PNG one (seed the cache like the existing disk-cache tests); (c) `render_app_tray_icon(Some(&valid_png), state)` returns 32×32 RGBA with non-zero pixels and differs between two states (dot color); `render_app_tray_icon(None, state)` equals `render_tray_icon_rgba(state)` output.

- [ ] **Step 3: Run to verify fail** — `cargo test --manifest-path src-tauri/Cargo.toml icons` and `... tray` → FAIL.

- [ ] **Step 4: Implement** — `base64_decode` in icons.rs (mirror of `base64_encode`, strict: reject invalid chars/padding); `resolve_app_icon_png` = `resolve_app_icon` → accept only `data:image/png;base64,` prefix → decode. `render_app_tray_icon`: `None` → `render_tray_icon_rgba(state)`; `Some` → `image::load_from_memory` → `imageops::resize(&img, 32, 32, FilterType::Triangle)` → `.to_rgba8()` as base, then overlay the shield (~14 px, lower-right, reuse `inside_shield` geometry scaled) with a dark outline + light fill, and the state-colored dot inside the shield (same palette as `render_tray_icon_rgba`).

- [ ] **Step 5: Run tests** → PASS. Commit: `git add src-tauri/Cargo.toml src-tauri/Cargo.lock src-tauri/src/icons.rs src-tauri/src/tray.rs && git commit -m "feat: per-app tray icon compositing"`.

---

### Task 4: Per-session state and menu builder (pure)

**Files:**
- Modify: `src-tauri/src/tray.rs`
- Test: `src-tauri/src/tray.rs` (tests module, extend `mk_profile`/`mk_session` helpers)

**Interfaces:**
- Consumes: `SessionSummary`, `AppProfile`, `list_categories`, `TrayState` palette.
- Produces: `tray::session_tray_state(session: &SessionSummary, pending_asks: usize, profiles: &[AppProfile], categories: &[CategoryDefinition]) -> TrayState`; `tray::build_app_tray_menu(app: &AppHandle, session: &SessionSummary, counts: (usize, usize), profile: &AppProfile, categories: &[CategoryDefinition]) -> Result<Menu<tauri::Wry>, String>`.

- [ ] **Step 1: Failing tests** — (a) `session_tray_state`: Bypassed session → Bypassed; blocked>0 or asks>0 → Attention; strict preset → Strict; otherwise Balanced (mirror `test_compute_tray_state_priority_order` cases for a single session). (b) `build_app_tray_menu` builds Ok for a sandboxed and a bypassed session (menu construction only; ids asserted via item ids where accessible, else just Ok).

- [ ] **Step 2: Run to verify fail** → FAIL.

- [ ] **Step 3: Implement** — `session_tray_state` applies `compute_tray_state`'s priority to one session; refactor `compute_tray_state` to: any Bypassed → Bypassed; any Attention (asks or `blocked_count > 0`) → Attention; else first session's `session_tray_state`; else Idle. Existing tray tests must still pass. Menu: disabled header `Name — preset label` (or `Name — Unprotected (Bypassed)`); disabled counts line `N allowed · N blocked`; when asks > 0 a clickable `open-prompts:<id>` line; `focus:<id>` "Focus window"; `open-app:<id>` "Open settings…"; preset submenu reusing `preset:<profile-id>:<preset-id>` ids and the current-preset marker; `disable:<id>`/`reenable:<id>` per mode; `quit-tray` "Quit Sandbox-It (keeps running apps alive)". Preset label: category preset label when found, else raw `preset_id`.

- [ ] **Step 4: Run tests** (`cargo test --manifest-path src-tauri/Cargo.toml tray`) → PASS. Commit: `git add src-tauri/src/tray.rs && git commit -m "feat: per-session tray state and menu"`.

---

### Task 5: Tray sync and wiring

**Files:**
- Modify: `src-tauri/src/tray.rs`
- Modify: `src-tauri/src/sessions.rs`
- Modify: `src-tauri/src/settings.rs`
- Modify: `src-tauri/src/lib.rs` (only if `init_tray` call site needs the sync)

**Interfaces:**
- Consumes: Tasks 1–4 (`per_app_tray_icons`, counts, `render_app_tray_icon`, `session_tray_state`, `build_app_tray_menu`); `resolve_app_icon_png`; `Manager::tray_by_id` / `remove_tray_by_id`; `TrayIcon::set_visible`; `focus_and_navigate`; `stop_session`.
- Produces: `tray::sync_app_trays(app: &AppHandle)`; `tray::handle_tray_menu_event(app: &AppHandle, id: &str)`; per-app tray ids `app-tray-{profile_id}`; `set_app_settings(app: tauri::AppHandle, settings: AppSettings)`.

- [ ] **Step 1: Extract the menu handler** — move `init_tray`'s `on_menu_event` closure body into `pub(crate) fn handle_tray_menu_event(app, id)` (all existing branches unchanged), add `close:<id>` → `SessionManager::stop_session(app, id)` (thread-spawned like the other async branches). `init_tray` calls it.

- [ ] **Step 2: Implement `sync_app_trays`** —
  - No global tray (`tray_by_id(TRAY_ID)` is None) → return.
  - Registry `static APP_TRAY_IDS: OnceLock<Mutex<HashSet<String>>>` tracks created per-app ids.
  - Toggle OFF: remove every registered id (`remove_tray_by_id`), clear registry, global `set_visible(true)`.
  - Toggle ON: load sessions/profiles/categories; for each session: icon = `render_app_tray_icon(resolve_app_icon_png(profile.icon.as_deref().unwrap_or(&profile.name)), session_tray_state(...))`; if tray exists → `set_icon` + `set_menu(build_app_tray_menu(...))`, else build `TrayIconBuilder::with_id(app-tray-<id>)` with `on_menu_event(handle_tray_menu_event)` and register. Remove registered ids not in the current session set. Global `set_visible(false)`.
  - Icon/menu updates on the main thread only (Tauri tray ops); spawn threads only where existing handlers already do.

- [ ] **Step 3: Wire it** — `emit_sessions_and_refresh_tray` (sessions.rs:445) calls `sync_app_trays(app)` before `refresh_tray(app)` (unthrottled); `init_tray` calls `sync_app_trays` at the end; `set_app_settings` gains the `AppHandle` param and calls `sync_app_trays(&app)` after successful save (autostart revert path unchanged).

- [ ] **Step 4: Verify** — `cargo test --manifest-path src-tauri/Cargo.toml` PASS; `pnpm test` PASS. Manual (`pnpm tauri dev` on macOS): toggle ON, launch an app → app icon + shield appears, global hidden; menu shows preset + counts; "Open settings" navigates; "Close app" stops it; last app exits → global icon returns. Toggle OFF → only the global icon.

- [ ] **Step 5: Commit** — `git add src-tauri/src/tray.rs src-tauri/src/sessions.rs src-tauri/src/settings.rs && git commit -m "feat: per-app tray sync and wiring"`.

---

### Task 6: Focus the app window

**Files:**
- Modify: `src-tauri/src/tray.rs`

**Interfaces:**
- Consumes: `escape::parentage` (Linux: `/proc`), `escape::ps_process_table` (macOS), `escape::children_of`, `escape::descendants`; `SessionSummary.pid` (the sidecar's pid); Task 5's `handle_tray_menu_event` and per-app tray builder.
- Produces: `tray::focus_session_app(app: &AppHandle, profile_id: &str)`; menu ids `focus:<profile_id>` handled; macOS per-app trays use `show_menu_on_left_click(false)` + `on_tray_icon_event` Click(Left).

- [ ] **Step 1: Implement `focus_session_app`** — look up the session pid; build parentage per platform (`/proc` vs `ps_process_table`), `children_of`, `descendants(pid)` → pid set. macOS: `osascript -l JavaScript -e 'function run(argv){ObjC.import("AppKit"); var want = argv.map(Number); var apps = $.NSWorkspace.sharedWorkspace.runningApplications; for (var i=0;i<apps.count;i++){var a=apps.objectAtIndex(i); if (want.indexOf(a.processIdentifier)>=0){a.activate(); return true;}} return false;}' <pids…>` (ignore failures). Linux: for each descendant pid run `xdotool search --pid <p> windowactivate` (best-effort; missing xdotool or no window → silent no-op; no wmctrl fallback — it cannot target by pid).

- [ ] **Step 2: Wire it** — `handle_tray_menu_event` gains `focus:<id>` → `focus_session_app`. macOS only (cfg): per-app trays built in `sync_app_trays` use `.show_menu_on_left_click(false)` and `.on_tray_icon_event(|_tray, event| if let TrayIconEvent::Click { button: MouseButton::Left, .. } = event { focus })`. Linux keeps the default (click → menu) and the `focus:` menu item.

- [ ] **Step 3: Verify** — `cargo test --manifest-path src-tauri/Cargo.toml` PASS. Manual macOS: launch a GUI app, left-click its tray icon → app window focuses; right-click → menu. Manual Linux/WSLg: "Focus window" menu item activates the app when xdotool is installed; CLI/TUI sessions → no-op, no crash.

- [ ] **Step 4: Commit** — `git add src-tauri/src/tray.rs && git commit -m "feat: focus app window from tray"`.

---

### Task 7: Whole-suite verification

**Files:** none (verification only)

- [ ] **Step 1:** `cargo test --manifest-path src-tauri/Cargo.toml` → all PASS.
- [ ] **Step 2:** `pnpm test` and `pnpm check` → PASS.
- [ ] **Step 3:** `pnpm tauri dev` smoke: toggle on/off, launch/stop one app, watch icon lifecycle and menu counts update on syncs. Note in the commit/PR that Linux DE behavior (tray host, xdotool focus) is unverified beyond WSLg assumptions.
- [ ] **Step 4:** Fix any fallout, re-run, commit fixes.