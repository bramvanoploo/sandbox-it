# App Settings (Login / Hidden / Close-to-Tray) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Three Settings toggles — start on login, start hidden (tray only), close to tray — backed by a Rust-owned settings file, wired into window lifecycle and Linux autostart.

**Architecture:** `settings.json` in `~/.config/sandbox-it` is the single source of truth, readable by Rust at startup. Two commands (get/set) serve the frontend; setting `start_on_login` writes/removes the XDG autostart file as a side effect. Window config starts hidden; setup shows it unless the setting is on (and tray init succeeded). Close-to-tray intercepts the window's `CloseRequested` and hides instead of exiting, keeping the process and its sessions alive.

**Tech Stack:** Tauri v2 (Rust), Svelte 5 runes, shadcn Switch, vitest, cargo test.

**Spec:** `docs/superpowers/specs/2026-12-17-app-settings-login-tray-design.md`

## Global Constraints

- Settings file: `~/.config/sandbox-it/settings.json` via `paths::config_dir()` (committed, stable). Keys: `start_on_login`, `start_hidden`, `close_to_tray`; all default `false`.
- Autostart: `~/.config/autostart/sandbox-it.desktop`, Linux/WSL2 only; removed when the toggle is off; no-op on other platforms.
- macOS: no autostart backend; the start-on-login toggle is hidden in the UI.
- UI scale stays in localStorage; do not move it.
- Never commit the user's WIP files (`src-tauri/src/bridge.rs`, `paths.rs`, `profiles/schema.rs`, `profiles/store.rs`, `src/lib/types/profile.ts`); add files by explicit path.
- No version bumps.

## Review Focus

1. Missing or corrupt `settings.json` at startup → defaults, app launches normally. (Task 1 tests)
2. Tray init fails while start-hidden is on → window must still show (otherwise no UI at all). (Task 2 helper test)
3. Close-to-tray off → closing the window exits exactly as today (`RunEvent::Exit` kills pipe sessions); the new code path must not alter it. (Task 2: registration is unconditional but the check is live per-event; verified by reading the diff + smoke)
4. Toggling start-on-login off removes the autostart file. (Task 1 test for render; removal smoke-checked)
5. Executable path with spaces → desktop `Exec=` line quotes it. (Task 1 test)
6. Failed `set_app_settings` invoke → UI reverts the toggle, no silent desync. (Task 3 test)
7. Startup must not flash the window when start-hidden is on (`visible: false` in config, `show()` in setup only when needed). (Task 2 config + setup order)

---

### Task 1: Rust settings module + commands

**Files:**
- Create: `src-tauri/src/settings.rs`
- Modify: `src-tauri/src/lib.rs` (add `pub mod settings;` and register both commands in `invoke_handler`)
- Test: `src-tauri/src/settings.rs` (inline `#[cfg(test)] mod tests`)

**Interfaces:**
- Consumes: `crate::paths::config_dir()` (existing), `dirs` crate (existing dependency).
- Produces (Task 2 uses `load_settings()`; Task 3 uses the two commands):
  - `pub struct AppSettings { pub start_on_login: bool, pub start_hidden: bool, pub close_to_tray: bool }` — `Serialize, Deserialize, Default, Clone, PartialEq`, snake_case serde (matches frontend key names).
  - `pub fn load_settings() -> AppSettings` — reads `settings.json`; missing/corrupt → `AppSettings::default()`.
  - `pub fn save_settings(settings: &AppSettings) -> Result<(), String>`.
  - Testable cores taking `&Path`: `load_settings_from(path) -> AppSettings`, `save_settings_to(path, settings) -> Result<(), String>`.
  - `pub fn render_autostart_entry(exec: &str) -> String` — full `.desktop` file content.
  - `pub fn apply_autostart(enabled: bool) -> Result<(), String>` — Linux: write/remove `~/.config/autostart/sandbox-it.desktop`; other platforms: `Ok(())`.
  - Commands: `get_app_settings() -> AppSettings`, `set_app_settings(settings: AppSettings) -> Result<(), String>` (saves, then `apply_autostart(settings.start_on_login)`).

- [ ] **Step 1: Write the failing tests** (inline module in `settings.rs`):

```rust
#[test] fn missing_file_yields_defaults()        // load_settings_from(nonexistent) == default (all false)
#[test] fn corrupt_json_yields_defaults()        // write "not json", load → defaults
#[test] fn round_trip_preserves_values()         // save {true,false,true}, load → equal
#[test] fn autostart_entry_quotes_exec_path()    // render_autostart_entry("/opt/My App/sandbox-it")
                                                 // contains Exec="/opt/My App/sandbox-it" (quoted),
                                                 // Name=Sandbox-It, X-GNOME-Autostart-enabled=true, Type=Application
```

Use `std::env::temp_dir()` with a unique subpath per test; clean up after.

- [ ] **Step 2: Run `cargo test settings` in `src-tauri`** — Expected: FAIL (module not compiled/registered).

- [ ] **Step 3: Implement `settings.rs`** per the Interfaces block. `render_autostart_entry` output (exact copy):

```
[Desktop Entry]
Type=Application
Name=Sandbox-It
Exec="<exec>"
Comment=Sandbox-It
X-GNOME-Autostart-enabled=true
Hidden=false
```

`apply_autostart(true)`: `dirs::config_dir()?.join("autostart")`, `create_dir_all`, write file with `render_autostart_entry(&std::env::current_exe()...)`. `apply_autostart(false)`: `remove_file`, ignore NotFound. Wrap in `#[cfg(target_os = "linux")]`; non-Linux body returns `Ok(())`.

- [ ] **Step 4: Run `cargo test settings`** — Expected: PASS (4 tests).

- [ ] **Step 5: Register module + commands in `lib.rs`** (`pub mod settings;`; add `settings::get_app_settings, settings::set_app_settings` to `invoke_handler`). Run `cargo check` — PASS.

- [ ] **Step 6: Commit** — `git add src-tauri/src/settings.rs src-tauri/src/lib.rs && git commit -m "feat: app settings backend (settings.json + Linux autostart)"`

### Task 2: Window lifecycle — hidden start + close-to-tray

**Files:**
- Modify: `src-tauri/tauri.conf.json` (window gets `"visible": false`)
- Modify: `src-tauri/src/lib.rs` (setup wiring + helper)
- Test: `src-tauri/src/lib.rs` (inline `#[cfg(test)]`)

**Interfaces:**
- Consumes: `settings::load_settings()` from Task 1; `tray::init_tray` returns `Result<(), String>` (already called in setup).
- Produces: nothing external — this task is pure wiring.

- [ ] **Step 1: Write the failing test** — `fn should_show_window(start_hidden: bool, tray_init_ok: bool) -> bool { !start_hidden || !tray_init_ok }`; test the 4 combinations (only `start_hidden && tray_init_ok` → false).

- [ ] **Step 2: Run `cargo test should_show`** — FAIL (fn undefined).

- [ ] **Step 3: Wire setup.** Restructure the existing tray-init block to keep the `Result`: on error keep the `eprintln!` warning and treat tray as failed. Then `let settings = settings::load_settings();` and `if should_show_window(settings.start_hidden, tray_ok) { if let Some(w) = app.get_webview_window("main") { let _ = w.show(); } }`. Add `"visible": false` to the window in `tauri.conf.json` so a hidden start never flashes.

- [ ] **Step 4: Close-to-tray interception.** Also in setup, unconditionally register on the main window:

```rust
if let Some(w) = app.get_webview_window("main") {
    w.on_window_event(|window, event| {
        if let tauri::WindowEvent::CloseRequested(api) = event {
            if settings::load_settings().close_to_tray {
                api.prevent_close();
                let _ = window.hide();
            }
        }
    });
}
```

Setting is read per close event (live toggling). When off, the event proceeds normally → existing `RunEvent::Exit` behavior unchanged. **Before writing:** verify the exact `CloseRequested`/`prevent_close()` signatures for the installed Tauri version via context7 (tauri).

- [ ] **Step 5: Verify** — `cargo test should_show` PASS; `cargo check` PASS.

- [ ] **Step 6: Commit** — `git add src-tauri/src/lib.rs src-tauri/tauri.conf.json && git commit -m "feat: hidden start and close-to-tray window handling"`

### Task 3: Frontend — store + Application card

**Files:**
- Modify: `src/lib/settings.ts` (add `AppSettings` interface + `DEFAULT_APP_SETTINGS`)
- Modify: `src/lib/settings.svelte.ts` (app settings state, load, set)
- Modify: `src/lib/settings.svelte.test.ts` (mock `@tauri-apps/api/core` invoke; new tests)
- Modify: `src/lib/components/SettingsPage.svelte` (Application card, 3 Switch rows, `isMacOS` prop)
- Modify: `src/App.svelte` (pass `{isMacOS}` to `<SettingsPage />`)

**Interfaces:**
- Consumes: commands `get_app_settings` / `set_app_settings` (Task 1); `Switch` component (`checked` bindable, `onchange(checked: boolean)`); `isMacOS` derived in App.svelte.
- Produces: `settingsStore.appSettings: AppSettings`, `settingsStore.setAppSetting(key: keyof AppSettings, value: boolean)`, consumed by SettingsPage only.

- [ ] **Step 1: Write the failing tests** (extend `settings.svelte.test.ts`; mock `invoke` from `@tauri-apps/api/core` with a controllable fake):
  - `init()` loads `appSettings` from a resolved `get_app_settings` result.
  - `setAppSetting('close_to_tray', true)` updates state optimistically and calls `set_app_settings` with `{ settings: <full object> }`.
  - `set_app_settings` rejects → state reverts to the previous object (no silent desync).

- [ ] **Step 2: Run `pnpm vitest run src/lib/settings.svelte.test.ts`** — Expected: FAIL.

- [ ] **Step 3: Implement.** `settings.ts`: `export interface AppSettings { start_on_login: boolean; start_hidden: boolean; close_to_tray: boolean }` + `DEFAULT_APP_SETTINGS` (all false). Store: `appSettings = $state<AppSettings>({ ...DEFAULT_APP_SETTINGS })`; `init()` also loads via `invoke('get_app_settings')` (catch → keep defaults, non-Tauri); `setAppSetting` optimistic + revert-on-error with `console.warn`.

- [ ] **Step 4: Run the tests** — PASS (all store tests green).

- [ ] **Step 5: SettingsPage card.** New `<Card class="p-5 space-y-3">` after the Interface card: heading "Application"; one row per setting — left: title + one-line muted subtitle, right: `<Switch>`; rows wired to `setAppSetting`. Subtitles: login → "Launch Sandbox-It automatically when you sign in."; hidden → "Start tray-only — no window appears."; tray → "Closing the window keeps Sandbox-It and running apps in the background." Wrap the login row in `{#if !isMacOS}` (prop `isMacOS: boolean`); App.svelte passes `{isMacOS}`. Disable switches while `appSettings` load fails is not needed — defaults render fine.

- [ ] **Step 6: Verify** — `pnpm test` PASS, `pnpm check` 0 errors, svelte-autofixer clean on both touched `.svelte` files.

- [ ] **Step 7: Commit** — `git add src/lib/settings.ts src/lib/settings.svelte.ts src/lib/settings.svelte.test.ts src/lib/components/SettingsPage.svelte src/App.svelte && git commit -m "feat: application toggles in settings page"`

### Task 4: Full verification

- [ ] **Step 1:** `pnpm test`, `pnpm check`, `cargo test`, `cargo check` — all green.
- [ ] **Step 2:** `git status --short` — only the user's five WIP files remain modified; nothing else uncommitted.