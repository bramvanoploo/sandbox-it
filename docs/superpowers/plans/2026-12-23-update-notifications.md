# Update Notifications & Self-Update Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Notify users of new GitHub releases in-app and in the tray, install them with confirmation where Tauri supports self-update, and show the release notes once after updating.

**Architecture:** A new Rust module `updates.rs` owns an update state machine, polls (startup + every 5 min), and emits `sandbox-it://update-state` to the frontend. macOS `.app` and Linux AppImage use `tauri-plugin-updater` (signed `latest.json` in the GitHub release); deb/rpm installs fall back to the GitHub releases API with a dismissible banner. The tray renders an update badge dot and a menu item; a one-time overlay shows release notes after an update.

**Tech Stack:** Tauri v2 (Rust), `tauri-plugin-updater`, `tauri-plugin-dialog`, `tauri-plugin-opener`, `reqwest` (Rust-side HTTP only — webview CSP forbids external fetches), Svelte 5 runes, vitest, cargo test.

**Spec:** `docs/superpowers/specs/2026-12-23-update-notifications-design.md`

## Global Constraints

- Never bump versions, tag, or publish a release (repo rule). Work stays on branch `feat/update-notifications`.
- All HTTP in Rust; the webview CSP (`connect-src 'self' ipc:`) must not gain external hosts.
- Svelte 5 runes style; follow existing patterns: settings via `settings.svelte.ts` store + `invoke`, events via `listen`, tray menu ids parsed by the pure `parse_tray_menu_id`.
- Dismissal applies only to the fallback (non-self-update) path and hides the notification surface (banner + tray item/dot) for that version until a newer version appears.
- Toggle `update_checks` defaults to **on**. Minisign keypair generated **without a password**.

## Review Focus

Failure modes the spec implies but no happy-path test exercises; each is pinned to a task test below.

1. **Offline / GitHub unreachable during a poll** — must produce an error state and retry next tick, never crash or show a stale banner. Pinned: `state_from_check` mapping test (Task 2).
2. **Version-string edge cases** — tag `v0.4.1` vs current `0.4.1`, equal versions, malformed strings. Pinned: `is_newer` / `strip_tag_prefix` tests (Task 1).
3. **Dismissed version reappearing** — dismissed `0.4.2` must stay hidden for `0.4.2` and for any *older* latest; a newer `0.4.3` shows again. Pinned: `notification_visible` truth-table test (Task 1).
4. **First launch after a manual update (no overlay state)** — `notes_seen_version` empty must initialize to current and never show the overlay. Pinned: `needs_notes_overlay` test (Task 1).
5. **Toggle off while an update is available** — banner and tray item must disappear; tray rebuilds on settings save. Pinned: settings round-trip test (Task 1) + tray cache-key test (Task 3).

---

### Task 1: Settings fields + notification logic (pure Rust + TS types)

**Files:**
- Modify: `src-tauri/src/settings.rs` (struct, `Default`, round-trip test)
- Modify: `src/lib/settings.ts` (interface + `DEFAULT_APP_SETTINGS`)
- Modify: `src-tauri/src/lib.rs` (add `pub mod updates;`)
- Create: `src-tauri/src/updates.rs` (pure functions + tests only)

**Interfaces:**
- Produces: `AppSettings { update_checks: bool, dismissed_update_version: String, notes_seen_version: String }`; TS `AppSettings` gains the same three fields (defaults: `true`, `""`, `""`).
- Produces (all in `updates.rs`, used by later tasks):
  - `fn strip_tag_prefix(tag: &str) -> &str` — `"v0.4.1"` → `"0.4.1"`.
  - `fn is_newer(candidate: &str, baseline: &str) -> bool` — numeric `major.minor.patch` compare; unparseable parts count as 0; empty baseline means "nothing dismissed".
  - `fn needs_notes_overlay(seen: &str, current: &str) -> bool` — `!seen.is_empty() && seen != current`.
  - `fn notification_visible(update_checks: bool, current: &str, latest: Option<&str>, dismissed: &str) -> bool` — `update_checks && is_newer(latest, current) && !(dismissed == latest || is_newer(dismissed, latest))`.

- [ ] **Step 1: Write the failing tests**

In `settings.rs` tests, extend `round_trip_preserves_all_fields` to set and assert the three new fields. In a new `updates.rs` test module:
- `notification_visible`: disabled → false; `latest == None` → false; `latest <= current` → false; dismissed `== latest` → false; dismissed newer than latest → false; dismissed `""` and latest newer → true; dismissed older than latest → true.
- `needs_notes_overlay("", "0.4.1")` → false; `("0.4.1", "0.4.2")` → true; `("0.4.2", "0.4.2")` → false.
- `is_newer("0.4.2", "0.4.1")` → true; `("0.4.1", "0.4.1")` → false; `("0.3.9", "0.4.1")` → false; `("garbage", "0.0.1")` → true; `strip_tag_prefix("v0.4.1")` → `"0.4.1"`.

- [ ] **Step 2: Run to verify failure** — `cargo test --manifest-path src-tauri/Cargo.toml` — expected: compile errors (fields/functions missing).

- [ ] **Step 3: Implement** — add the three settings fields (+ defaults; no sanitize constraints), the TS interface/defaults, and the four pure functions in `updates.rs` exactly per the signatures above. Register `pub mod updates;` in `lib.rs`.

- [ ] **Step 4: Run tests** — `cargo test --manifest-path src-tauri/Cargo.toml` → PASS; `pnpm check` → clean.

- [ ] **Step 5: Commit** — `git add src-tauri/src/settings.rs src-tauri/src/lib.rs src-tauri/src/updates.rs src/lib/settings.ts && git commit -m "feat(updates): settings fields and notification logic"`

---

### Task 2: Updater plugin, state machine, polling, commands

**Files:**
- Modify: `src-tauri/Cargo.toml` (add `tauri-plugin-updater = "2"`, `reqwest = { version = "0.12", default-features = false, features = ["json", "rustls-tls"] }`)
- Modify: `src-tauri/tauri.conf.json` (`bundle.createUpdaterArtifacts: true`; `plugins.updater` with `pubkey` + `endpoints: ["https://github.com/bramvanoploo/sandbox-it/releases/latest/download/latest.json"]`)
- Modify: `src-tauri/src/settings.rs` (add `pub fn persist_settings(app: &tauri::AppHandle, settings: &AppSettings) -> Result<(), String>` — sanitize, `save_settings_to`, refresh cache)
- Modify: `src-tauri/src/updates.rs` (state, check loop, commands)
- Modify: `src-tauri/src/lib.rs` (register plugin, commands, spawn poller in setup)

**Interfaces:**
- Consumes: Task 1 settings fields + pure functions.
- Produces: `pub struct UpdateState` (serde camelCase: `status: String` ∈ `idle|checking|available|downloading|error`, `current: String`, `latest: Option<String>`, `self_update: bool`, `html_url: Option<String>`, `notes: Option<String>`, `error: Option<String>`, `dismissed: bool`); `static UPDATE_STATE: OnceLock<Mutex<UpdateState>>`.
- Produces commands (registered in `lib.rs`): `get_update_state(app) -> UpdateState`, `start_update(app) -> Result<(), String>`, `dismiss_update(app) -> Result<(), String>`.
- Produces: `fn spawn_update_poller(app: AppHandle)`, `async fn run_update_flow(app: AppHandle) -> Result<(), String>` (Task 3 tray item calls this), event name `sandbox-it://update-state`.
- Produces: `fn self_update_supported() -> bool` — macOS: true; Linux: `std::env::var_os("APPIMAGE").is_some()`; else false.
- Produces: `fn state_from_check(current: &str, result: Result<Option<(String, String)>, String>) -> UpdateState` — pure mapping: `Ok(Some((version, html_url)))` newer than current → `available`; `Ok(None)` → `idle`; `Err` → `error`. (`(version, html_url)` comes from plugin check or the GitHub API.)

- [ ] **Step 1: Write the failing test** — `state_from_check` cases: newer version → `available` + latest/html_url set; `Ok(None)` → `idle`; `Err("network")` → `error` with message, `latest: None`. Run `cargo test` → fail (function missing).

- [ ] **Step 2: Generate the signing keypair (user secret action)** — `pnpm tauri signer generate -w ~/.tauri/sandbox-it-updater.key` (no password); copy the printed public key into `tauri.conf.json` `plugins.updater.pubkey`. Note for the user: add the private key file content as repo secret `TAURI_SIGNING_PRIVATE_KEY`.

- [ ] **Step 3: Implement the state machine** — in `updates.rs`: `UpdateState`, `UPDATE_STATE`, `self_update_supported`, `state_from_check`, `run_check(app)`. Auto path: `app.updater()?.check().await` via `UpdaterExt` → `(update.version, format!("https://github.com/bramvanoploo/sandbox-it/releases/tag/v{}", update.version))` (html_url constructed from the version — no extra API call). Fallback path: reqwest GET `https://api.github.com/repos/bramvanoploo/sandbox-it/releases/latest` with `User-Agent: sandbox-it` header → `(strip_tag_prefix(tag_name), html_url, body)`. Compare with `is_newer`; set state, emit `sandbox-it://update-state`; `dismissed` = `!self_update && (dismissed == latest || is_newer(dismissed, latest))` (same hide rule as `notification_visible`). reqwest helper: one `fn gh_release(latest: bool, tag: Option<&str>) -> Result<(String /*version*/, String /*html_url*/, String /*body*/), String>`.

- [ ] **Step 4: Implement commands + flow** — `get_update_state`; `dismiss_update` (persist `dismissed_update_version = latest` via `settings::persist_settings`, re-emit state); `run_update_flow`: if `!self_update_supported()` → open `html_url` via `tauri_plugin_opener::OpenerExt` → Ok; else native confirm `MessageDialog::new().set_title("Update Sandbox-It").set_text(format!("Install {latest}? The app will restart.")).set_buttons(MessageDialogButtons::YesNo).blocking_show()` (safe off the main thread — command is async), on Yes: state `downloading` + emit, `check()` → `download_and_install(|_, _| {}, || {})` → `app.restart()`; errors → `error` state + emit + Err. `start_update` = async wrapper around `run_update_flow`.

- [ ] **Step 5: Wire lib.rs** — `.plugin(tauri_plugin_updater::Builder::new().build())` (cfg desktop) in setup; setup spawns `updates::spawn_update_poller(app.handle().clone())` (loop: if `update_checks` → `run_check`; `tauri::async_runtime::sleep(300s)`); register the three commands in `invoke_handler`.

- [ ] **Step 6: Verify** — `cargo test --manifest-path src-tauri/Cargo.toml` → PASS; `cargo build --manifest-path src-tauri` → compiles (conf `generate_context!` accepts the new plugin config). Manual: `pnpm tauri dev`, no banner while on 0.4.1 (no `latest.json` in the current release — expected).

- [ ] **Step 7: Commit** — `git add src-tauri/Cargo.toml src-tauri/tauri.conf.json src-tauri/src/settings.rs src-tauri/src/updates.rs src-tauri/src/lib.rs && git commit -m "feat(updates): updater plugin, polling, and update commands"`

---

### Task 3: Tray badge dot + menu item

**Files:**
- Modify: `src-tauri/src/tray.rs`
- Modify: `src-tauri/src/settings.rs` (tray sync condition in `set_app_settings` includes `update_checks` change)

**Interfaces:**
- Consumes: Task 2 `UPDATE_STATE` + `notification_visible`; Task 2 `run_update_flow`.
- Produces: `render_tray_icon_rgba_with_accent(state: TrayState, accent: Option<[u8;3]>, update_badge: bool) -> (Vec<u8>, u32, u32)` — when `update_badge`, draw a small blue dot `[59, 130, 246, 255]` centered `(25.5, 6.5)` r=3.0, outline 4.0 (top-right; state dot stays bottom-right). `render_app_tray_icon` passes `false` (per-app icons never badge). Tray menu gains item id `"update-start"` labeled `format!("Update available: {current} → {latest}")` when `notification_visible` holds; `parse_tray_menu_id("update-start")` → `TrayMenuAction::Update` → `tauri::async_runtime::spawn(run_update_flow(app))`. Cache keys (`icon_key`, `GlobalMenuKey`) include the badge flag / update label so refreshes rebuild when state changes.

- [ ] **Step 1: Write the failing tests** — `parse_tray_menu_id("update-start") == TrayMenuAction::Update`; render with `update_badge: true` sets a non-transparent pixel at (25, 6) (badge present) while `false` leaves it transparent; update existing icon-render call sites/tests for the new signature. Run `cargo test` → fail.

- [ ] **Step 2: Implement** — badge parameter + pixel draw; `refresh_tray_inner` reads `UPDATE_STATE` + settings, computes `update_badge` and the menu item, includes both in cache keys; `init_tray` passes current badge state; `build_tray_menu` gains the update item; `handle_tray_menu_event` maps `Update`; per-app path passes `false`; `set_app_settings` adds `update_checks` change to the background tray-sync condition. Run `cargo test` → PASS.

- [ ] **Step 3: Commit** — `git add src-tauri/src/tray.rs src-tauri/src/settings.rs && git commit -m "feat(updates): tray update badge and menu item"`

---

### Task 4: Frontend — update store, sidebar banner, settings toggle

**Files:**
- Create: `src/lib/updates.svelte.ts`
- Create: `src/lib/components/UpdateBanner.svelte`
- Modify: `src/App.svelte` (banner above the System & Diagnostics button, inside the sidebar's bottom `div.p-2.border-t`)
- Modify: `src/lib/components/SettingsPage.svelte` (Switch row "Check for updates")

**Interfaces:**
- Consumes: Task 2 commands (`get_update_state`, `start_update`, `dismiss_update`) + event `sandbox-it://update-state`; Task 1 settings fields (`update_checks` in the existing settings store).
- Produces: `updatesStore` (runes class, same pattern as `settingsStore`): `state = $state<UpdateState>({...idle defaults})`, `init()` (invoke + `listen`, unlisten on teardown), `startUpdate()`, `dismiss()`. `UpdateState` TS type: `{ status: 'idle'|'checking'|'available'|'downloading'|'error'; current: string; latest: string | null; selfUpdate: boolean; htmlUrl: string | null; notes: string | null; error: string | null; dismissed: boolean }`.
- Banner layout (self-update path): "Update available" + `{current} → {latest}` + button "Update" + "Release notes" link (opens `htmlUrl`). Fallback path: button "View release" (same `startUpdate`, which opens the URL) + dismiss "×" (calls `dismiss`). Hidden unless `state.status === 'available' && !state.dismissed && settingsStore.appSettings.update_checks`.

- [ ] **Step 1: Implement the store** — `src/lib/updates.svelte.ts` per the interface above; `init()` called from `App.svelte` mount alongside `settingsStore.init()`.

- [ ] **Step 2: Implement the banner + wire into App.svelte** — `UpdateBanner.svelte` styled like the sidebar buttons (`text-xs`, `rounded-md`, `border-border`, primary accent on the button); insert above the diagnostics button; show/hide per the visibility rule; on `startUpdate` failure show the error inline (`state.error`).

- [ ] **Step 3: Settings toggle** — add a `Switch` row in `SettingsPage.svelte` bound to `update_checks` via `settingsStore.setAppSetting('update_checks', checked)`, matching the existing row markup.

- [ ] **Step 4: Verify** — `pnpm check` → clean; `pnpm test` → PASS; `pnpm tauri dev` manual: toggle off hides nothing visible on 0.4.1 (no update yet), toggle on shows nothing until a newer release exists.

- [ ] **Step 5: Commit** — `git add src/lib/updates.svelte.ts src/lib/components/UpdateBanner.svelte src/App.svelte src/lib/components/SettingsPage.svelte && git commit -m "feat(updates): update banner and settings toggle"`

---

### Task 5: Post-update release-notes overlay

**Files:**
- Modify: `src-tauri/src/updates.rs` (+ commands `get_post_update_state`, `mark_notes_seen`)
- Modify: `src-tauri/src/lib.rs` (register both commands)
- Create: `src/lib/components/ReleaseNotesOverlay.svelte`
- Modify: `src/App.svelte` (render overlay when needed)

**Interfaces:**
- Consumes: Task 1 `needs_notes_overlay` + `notes_seen_version`; Task 2 `gh_release` helper + `app.restart()` (Task 2).
- Produces: `get_post_update_state(app) -> { needsOverlay: bool, version: String, notes: String, htmlUrl: String }` — overlay when `needs_notes_overlay(notes_seen_version, current)`; notes/body fetched via `gh_release(false, Some(current_tag))`, fetch failure → empty notes + fallback html_url `https://github.com/bramvanoploo/sandbox-it/releases`; `mark_notes_seen(app)` persists `notes_seen_version = current`.
- Overlay layout: modal card — "Sandbox-It updated to {version}", notes as plain text (`whitespace-pre-wrap`), "View on GitHub" link, "Got it" button → `mark_notes_seen` + close. Shown once per update because `mark_notes_seen` pins the version.

- [ ] **Step 1: Implement Rust commands** — per interface; `cargo test` still PASS (no new pure logic beyond Task 1's).

- [ ] **Step 2: Implement overlay component + App.svelte wiring** — store action `postUpdate` fetched on init; overlay rendered above everything (`fixed inset-0 z-50`, backdrop); "Got it" calls `mark_notes_seen`.

- [ ] **Step 3: Verify** — `pnpm check`, `cargo test` PASS; manual: set `notes_seen_version` to an older value in `~/.config/sandbox-it/settings.json`, relaunch dev → overlay shows once; close → gone after restart.

- [ ] **Step 4: Commit** — `git add src-tauri/src/updates.rs src-tauri/src/lib.rs src/lib/components/ReleaseNotesOverlay.svelte src/App.svelte && git commit -m "feat(updates): post-update release notes overlay"`

---

### Task 6: Release pipeline + docs

**Files:**
- Modify: `.github/workflows/release.yml` (build job env: `TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY }}`)
- Modify: `docs/architecture.md` (mention `updates.rs` module, new settings fields, tray badge)

**Interfaces:** Consumes Task 2's `createUpdaterArtifacts` config; `tauri-action` signs bundles and uploads `latest.json` + `.sig` assets when the key env is set.

- [ ] **Step 1: Workflow env** — add the env line to the `build` job; no other workflow changes.

- [ ] **Step 2: Docs** — one line each in `docs/architecture.md`: `updates.rs` in the backend module list; settings fields in the data-layout table note; tray badge in the tray description.

- [ ] **Step 3: Verify** — `pnpm check`, `cargo test` PASS; re-read workflow diff for correct job/env placement.

- [ ] **Step 4: Commit** — `git add .github/workflows/release.yml docs/architecture.md && git commit -m "chore(release): updater signing env and docs"`

---

## After all tasks

- User action: add `TAURI_SIGNING_PRIVATE_KEY` repo secret (private key generated in Task 2 Step 2).
- Self-update becomes effective with the next tagged release (first one containing `latest.json`); deb/rpm users see updates immediately via the API path.
- Do not bump versions or tag (repo rule) — releasing is the user's call.