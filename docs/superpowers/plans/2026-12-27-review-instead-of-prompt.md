# Review-instead-of-prompt Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Delete Sandbox-It's permission prompts, guarantee the tray as a control surface while a sandboxed app runs, and make the Activity tab the place to grant or block.

**Architecture:** The runtime has one ask hook (network) and fails closed after 30 s, so prompts are removed rather than surfaced differently. Denials stay enforced and are recorded in Activity, which already dedupes and offers Allow/Block. A shortcut launch with no running GUI starts the app hidden so the tray exists, and exits once its last session ends.

**Tech Stack:** Tauri v2 (Rust), Svelte 5 / TypeScript, vitest, `cargo test`.

**Spec:** `docs/superpowers/specs/2026-12-27-review-instead-of-prompt-design.md`

## Global Constraints

- Enforcement stays fail-closed. Removing prompts must not turn any denial into an allow.
- No new dependencies.
- Linux, WSL2/WSLg and macOS parity; nothing Linux-only or macOS-only.
- Native launchers keep owning the child's stdio (`run_with_tray_bridge` spawns the sidecar from the launcher process).
- Never bump a version or cut a release.
- Rust tests are inline `#[cfg(test)]`; run with `cargo test` from `src-tauri`. Frontend tests are vitest (`npm test`); type check is `npm run check`.

## Review Focus

1. A stored profile still carrying a `prompts` block must load, not fail schema validation. → Task 1, Step 2.
2. A shortcut launch with no GUI running must still launch the app even when no tray host appears. → Task 3, Step 1.
3. A GUI started hidden must not exit while a session is running. → Task 4, Step 3.
4. Granting a read-blocked path must write `allowRead`, never `allowWrite`. → Task 5, Step 1.
5. The tray must still show Attention on `blocked_count` now that `pending_ask_count` is gone. → Task 1, Step 6.

---

### Task 1: Remove the prompt machinery from the backend

**Files:**
- Modify: `src-tauri/src/profiles/schema.rs`
- Modify: `src-tauri/src/sessions.rs`
- Modify: `src-tauri/src/activity.rs`
- Modify: `src-tauri/src/lib.rs`
- Modify: `src-tauri/src/tray.rs`

**Interfaces:**
- Consumes: nothing.
- Produces: `build_sidecar_args(settings_path, profile, events_fd, control_fd) -> Vec<String>` with no `--ask-network`; `SessionSummary` without `pending_ask_count`; `compute_tray_state(sessions, profiles, categories) -> TrayState` (the `pending_asks: usize` parameter is gone).

- [x] **Step 1: Rewrite the ask-network test so it fails**

In `sessions.rs`, replace `test_build_sidecar_args_includes_ask_network_only_when_enabled_and_network_active` with `test_build_sidecar_args_never_passes_ask_network`: build args for a profile with `prompts`-equivalent flags enabled and both FDs present, and assert the result contains no `--ask-network` and no `--ask-timeout-ms`.

Run: `cargo test test_build_sidecar_args_never_passes_ask_network`
Expected: FAIL — `--ask-network` is still present.

- [x] **Step 2: Drop `PromptsConfig` from the schema**

Delete the `PromptsConfig` struct and the `prompts` field on `AppProfile`, plus the schema tests that assert `always_allowed_network` / `always_allowed_filesystem`. Add `test_profile_with_legacy_prompts_block_still_loads`: parse a JSON profile containing `"prompts": { "enabled": true, "mutedNetwork": ["x"] }` and assert it deserializes.

Run: `cargo test test_profile_with_legacy_prompts_block_still_loads`
Expected: PASS once the field is gone (no `deny_unknown_fields`).

- [x] **Step 3: Strip the ask path from `sessions.rs`**

Remove `AskDecision`, `respond_to_ask` (both the inherent method and the `#[tauri::command]`), `pending_asks`, `list_pending_asks`, `format_ask_response_json`, the `--ask-network` branch in `build_sidecar_args`, and the mute branch in `handle_sidecar_line`. Keep `send_control_line` — live Allow/Block still uses it. Delete `pending_asks` retention in `remove_session_if_id`.

- [x] **Step 4: Strip `PendingAsk` from `activity.rs`**

Remove the `PendingAsk` struct, the `ParsedSidecarEvent::Ask` variant and the `"ask_network"` parse branch, and the test that asserts on it.

- [x] **Step 5: Unregister the commands in `lib.rs`**

Remove `sessions::list_pending_asks` and `sessions::respond_to_ask` from `invoke_handler`.

- [x] **Step 6: Strip prompt state from `tray.rs`**

Remove `pending_ask_count` from `SessionSummary` and the tray state structs, the `open-prompts:` menu ids and `TrayMenuAction::OpenPrompts`, and the "permission prompt(s) waiting" items. `compute_tray_state` and `session_tray_state` keep returning `TrayState::Attention` on `blocked_count > 0`. Add `test_tray_attention_requires_blocked_count`: a session with `blocked_count > 0` and no pending-ask field yields `TrayState::Attention`.

Run: `cargo test`
Expected: PASS, no compile errors.

- [x] **Step 7: Commit**

```bash
git add src-tauri/src && git commit -m "remove runtime permission prompts"
```

---

### Task 2: Remove the prompt UI and update docs

**Files:**
- Delete: `src/lib/components/tabs/PromptsTab.svelte`
- Delete: `src/lib/components/AskPromptModal.svelte`
- Modify: `src/lib/api/sessions.ts`
- Modify: `src/App.svelte`
- Modify: `src/lib/components/tabs/OverviewTab.svelte`
- Modify: `src/lib/components/AboutPage.svelte`
- Modify: `src/lib/api/wrappers.test.ts`
- Modify: `docs/profiles.md`, `docs/architecture.md`, `docs/usage.md`

**Interfaces:**
- Consumes: Task 1's removed commands.
- Produces: `sessionsApi` without `listPendingAsks`, `respondToAsk`, `onAskPrompt`; `App.svelte` tab list without `prompts`.

- [x] **Step 1: Rewrite the wrapper test so it fails**

In `wrappers.test.ts`, drop the `respondToAsk` and `listPendingAsks` assertions and assert `sessionsApi` exposes neither key.

Run: `npm test -- src/lib/api/wrappers.test.ts`
Expected: FAIL while the keys still exist.

- [x] **Step 2: Strip the API and app state**

Remove `listPendingAsks`, `respondToAsk`, `onAskPrompt` and the `PendingAsk` / `AskDecision` imports from `sessions.ts`. In `App.svelte` remove `pendingAsks`, `activeAsk`, the respond handler, the ask listener, the `AskPromptModal` usage, the `prompts` tab id and label, and the `PromptsTab` import. Remove the always-allowed indicator from `OverviewTab.svelte` and its `prompts` navigation target. Replace the AboutPage "Prompts" entry with one describing review-and-grant from Activity.

- [x] **Step 3: Delete the two components**

Delete `PromptsTab.svelte` and `AskPromptModal.svelte`.

- [x] **Step 4: Update the docs**

`profiles.md`: drop the `prompts` block from the example profile and any prose about prompts. `architecture.md`: drop the Prompts tab from the tab list and the ask plumbing from the sidecar/session description. `usage.md`: describe reviewing Activity and granting from there.

- [x] **Step 5: Verify**

Run: `npm run check && npm test`
Expected: PASS, no references to `prompts`, `PendingAsk` or `AskDecision` remain in `src/`.

- [x] **Step 6: Commit**

```bash
git add src docs && git commit -m "remove prompt UI, review from Activity instead"
```

---

### Task 3: Start the app hidden when a shortcut finds no GUI

**Files:**
- Modify: `src-tauri/src/bridge.rs`
- Modify: `src-tauri/src/main.rs`
- Modify: `src-tauri/src/lib.rs`

**Interfaces:**
- Consumes: `run_with_tray_bridge(sidecar_path, runtime_path, profile, work_dir, stream) -> i32`.
- Produces: `wait_for_daemon_socket(timeout: Duration) -> bool`; `spawn_hidden_gui(profile_id: &str) -> std::io::Result<std::process::Child>`; `main.rs` accepts `--run-hidden <id>`.

- [x] **Step 1: Write the failing test for socket waiting**

In `bridge.rs`, add `test_wait_for_daemon_socket`: create a listening `UnixStream` bound to a temp socket path and assert `wait_for_daemon_socket(Duration::from_millis(200))` is `true`; assert it is `false` for a path nothing binds within the timeout.

Run: `cargo test test_wait_for_daemon_socket`
Expected: FAIL — function does not exist.

- [x] **Step 2: Implement the fallback**

In `run_headless_profile`, replace the standalone fallback with: `spawn_hidden_gui(&profile.id)`, then `wait_for_daemon_socket(Duration::from_secs(5))`; on `true` reconnect and `run_with_tray_bridge`, on `false` keep the existing standalone launch so the app always starts.

- [x] **Step 3: Add the hidden launch path**

`main.rs`: parse `--run-hidden <id>` and call a new `sandbox_it_lib::run_hidden(profile_id)` that runs the Tauri app with a static `HIDDEN_LAUNCH` flag set. `lib.rs`: `should_show_window(start_hidden || HIDDEN_LAUNCH, tray_ok)` so the window is destroyed as today, and shown when tray init fails.

- [x] **Step 4: Verify**

Run: `cargo test`
Expected: PASS.

- [x] **Step 5: Commit**

```bash
git add src-tauri/src && git commit -m "start hidden GUI when a shortcut finds no tray host"
```

---

### Task 4: Ephemeral lifecycle and Quit gating

**Files:**
- Modify: `src-tauri/src/tray.rs`
- Modify: `src-tauri/src/sessions.rs`
- Modify: `src-tauri/src/lib.rs`

**Interfaces:**
- Consumes: Task 3's `HIDDEN_LAUNCH`.
- Produces: `tray_quit_available(session_count: usize) -> bool`; `should_exit_when_idle(hidden_launch: bool, window_shown: bool, session_count: usize) -> bool`.

- [x] **Step 1: Write the failing tray-gating test**

In `tray.rs`, add `test_tray_quit_available`: `tray_quit_available(0)` is `true`, `tray_quit_available(1)` is `false`.

Run: `cargo test test_tray_quit_available`
Expected: FAIL — function does not exist.

- [x] **Step 2: Gate the Quit item**

Implement `tray_quit_available` and disable the `quit-tray` menu item in `build_tray_menu` when any session is running. Add the blocked count to the tray menu text where prompts used to be counted.

- [x] **Step 3: Write the failing lifecycle test**

In `sessions.rs`, add `test_should_exit_when_idle`: true only when `hidden_launch` is true, `window_shown` is false and `session_count` is 0; false for a running session, a shown window, or a normal launch.

Run: `cargo test test_should_exit_when_idle`
Expected: FAIL — function does not exist.

- [x] **Step 4: Implement the lifecycle**

Implement `should_exit_when_idle`. Track `window_shown` (set when the main window is shown or recreated) and, after a session is removed, exit the app when the predicate holds.

- [x] **Step 5: Verify**

Run: `cargo test`
Expected: PASS.

- [x] **Step 6: Commit**

```bash
git add src-tauri/src && git commit -m "keep the tray alive while apps run"
```

---

### Task 5: Grant read-blocked paths from Activity

**Files:**
- Modify: `src-tauri/src/sessions.rs`
- Modify: `src/lib/api/sessions.ts`
- Modify: `src/lib/components/tabs/ActivityTab.svelte`

**Interfaces:**
- Consumes: `ActivityEntry.read_blocked`.
- Produces: `allow_blocked_path(profile_id, path, read: bool) -> Result<(), String>`; `apply_path_allow_rule(profile, path, read: bool)`.

- [x] **Step 1: Write the failing test**

In `sessions.rs`, add `test_read_blocked_grant_writes_allow_read`: granting a read-blocked path pushes to `filesystem.allow_read` and leaves `filesystem.allow_write` untouched; a write grant still pushes to `allow_write`.

Run: `cargo test test_read_blocked_grant_writes_allow_read`
Expected: FAIL — the grant only writes `allow_write`.

- [x] **Step 2: Implement the read grant**

Thread a `read` flag through `allow_blocked_path` and `apply_path_allow_rule`: when `read`, push to `allow_read` and skip the `own_data_dirs` addition. The existing deny-coverage checks stay.

- [x] **Step 3: Show the button**

In `ActivityTab.svelte`, show the Allow button for read-blocked file rows and pass `read: entry.readBlocked` through `sessionsApi.allowBlockedPath`.

- [x] **Step 4: Verify**

Run: `cargo test && npm run check`
Expected: PASS.

- [x] **Step 5: Commit**

```bash
git add src-tauri/src src && git commit -m "allow read-blocked paths from Activity"
```

---

### Task 6: Search Activity

> Already implemented on `development` (search input + `query` filter in
> `filterAndSortActivity`); the steps below describe existing code, not new work.

**Files:**
- Modify: `src/lib/api/sessions.ts`
- Modify: `src/lib/api/sessions.test.ts`
- Modify: `src/lib/components/tabs/ActivityTab.svelte`

**Interfaces:**
- Consumes: `filterAndSortActivity(entries, outcomeFilter)`.
- Produces: `filterAndSortActivity(entries, outcomeFilter, query: string)`.

- [x] **Step 1: Write the failing test**

In `sessions.test.ts`, extend the `filterAndSortActivity` tests with a `query` argument: a query matches case-insensitively on `target` and an empty query matches all.

Run: `npm test -- src/lib/api/sessions.test.ts`
Expected: FAIL — the parameter does not exist.

- [x] **Step 2: Implement the filter**

Add the `query` parameter to `filterAndSortActivity` and apply it before the outcome filter.

- [x] **Step 3: Add the input**

Add a search input above the list in `ActivityTab.svelte`, bound to the query, keeping the existing outcome filter and show-more pager.

- [x] **Step 4: Verify**

Run: `npm test && npm run check`
Expected: PASS.

- [x] **Step 5: Commit**

```bash
git add src && git commit -m "search Activity entries"
```