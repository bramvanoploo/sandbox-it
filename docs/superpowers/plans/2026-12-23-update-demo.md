# Update-Demo Development Section Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A dev-only settings section that injects mock update states (available / error / release-notes overlay) through the real update surfaces, with nothing reaching production builds.

**Architecture:** A Rust dev command sets fake `UpdateState`s through the existing `set_and_emit` path (banner + tray light up together) and pauses the poller via a flag while a demo is active; the overlay demo is a pure frontend mock object in the store; the UI section is gated by `import.meta.env.DEV` and the command refuses at runtime in release builds.

**Tech Stack:** Tauri v2 (Rust), Svelte 5 runes, Vitest, svelte-check.

**Spec:** `docs/superpowers/specs/2026-12-23-update-demo-design.md`

## Global Constraints

- Demo state is in-memory only: never written to `settings.json`, gone on restart.
- Production exclusion: the section renders only when `import.meta.env.DEV`; `demo_update` returns `Err` when `!cfg!(debug_assertions)`.
- Mock states are inert; demo-available uses `self_update: false` so its Update button takes the normal (open release page) path.
- No version bumps. Svelte 5 runes; new non-trivial logic gets tests.

## Review Focus

- Poller overwrites the demo within 5 min → `run_check` returns early while `demo_active()`; pinned by the flag's set/clear semantics test (full-path proof is a manual `pnpm tauri dev` check).
- Demo bleeding into `settings.json` → no demo code path calls `persist_settings`; verified by inspection in Task 1's review, plus the store tests assert no persistence commands fire.
- Release build showing demo UI → Task 3 greps the production bundle for the section's label and expects no match.
- Toggling a demo off while the other is on → the second `demo_update(kind)` replaces the first; local component state tracks the active one (Task 3).
- Overlay demo's "Got it" calls the real `mark_notes_seen`, pinning the current version — same as a real first run; harmless (Task 2 test asserts the call, not the persistence side effect).

---

### Task 1: Rust demo injection (command, flag, pure state)

**Files:**
- Modify: `src-tauri/src/updates.rs`
- Modify: `src-tauri/src/lib.rs`
- Test: `src-tauri/src/updates.rs` (existing `mod tests`)

**Interfaces:**
- Produces: `pub enum DemoKind { Available, Error }`; `fn demo_state(kind: DemoKind, current: &str) -> UpdateState`; `fn demo_active() -> bool`; `fn set_demo(active: bool)`; `#[tauri::command] pub async fn demo_update(app: tauri::AppHandle, kind: Option<String>) -> Result<UpdateState, String>`.
- Consumes: existing `set_and_emit`, `run_check`, `current_state`, `UpdateState`/`UpdateStatus`.

- [ ] **Step 1: Write the failing test** — `demo_state_cases`: available → `status == UpdateStatus::Available`, `latest == Some("0.4.9")`, `self_update == false`, `html_url == Some("https://github.com/bramvanoploo/sandbox-it/releases")`, `current` passed through; error → `status == UpdateStatus::Error`, `error` non-empty; both with `dismissed == false`.
- [ ] **Step 2: Run** `cargo test demo_state_cases` in `src-tauri` → FAIL (undefined).
- [ ] **Step 3: Implement** in `updates.rs`: `static DEMO_ACTIVE: AtomicBool`; `demo_active()`/`set_demo()`; `demo_state(kind, current)` with `DEMO_VERSION = "0.4.9"` and `DEMO_ERROR = "Demo install failed (mock)"`; `demo_update` command: `Err("demo unavailable")` when `!cfg!(debug_assertions)`; `Some("available")`/`Some("error")` → `set_demo(true)`, `state = demo_state(...)`, `set_and_emit`, `Ok(state)`; any other `Some(_)` → `Err("unknown demo kind")`; `None` → `set_demo(false)`, `await run_check(&app)`, `Ok(current_state())`. Add `if demo_active() { return; }` as the first line of `run_check`. Register `updates::demo_update` in `lib.rs` after `mark_notes_seen`.
- [ ] **Step 4: Run** `cargo test` in `src-tauri` → all PASS.
- [ ] **Step 5: Commit** — `git add src-tauri/src/updates.rs src-tauri/src/lib.rs && git commit -m "feat(updates): dev-only demo state injection"`.

### Task 2: Frontend demo wiring (api + store)

**Files:**
- Modify: `src/lib/api/updates.ts`
- Modify: `src/lib/updates.svelte.ts`
- Test: `src/lib/updates.svelte.test.ts`

**Interfaces:**
- Produces: `demoUpdate(kind: 'available' | 'error' | null): Promise<UpdateState>`; store methods `demo(kind: 'available' | 'error')`, `stopDemo()`, `showDemoNotes()`.
- Consumes: Task 1's `demo_update` command; existing store/listener.

- [ ] **Step 1: Write the failing tests** — `demo('available')` sets `state` to the returned payload; `stopDemo()` sets `state` from the `null` call; `showDemoNotes()` sets `postUpdate` with `needsOverlay: true`, mock non-empty `notes`, and `version` from `state.current`; assert no persistence command (`set_app_settings`) is invoked.
- [ ] **Step 2: Run** `pnpm vitest run src/lib/updates.svelte.test.ts` (nvm PATH) → FAIL (methods undefined).
- [ ] **Step 3: Implement** — `api/updates.ts`: `demoUpdate` invoking `demo_update`; store: `demo`/`stopDemo` invoke and assign the returned state; `showDemoNotes` sets `postUpdate = { needsOverlay: true, version: this.state.current || '0.4.1', notes: 'Demo release notes:\n- Mock change one\n- Mock change two', htmlUrl: 'https://github.com/bramvanoploo/sandbox-it/releases' }`.
- [ ] **Step 4: Run** the test file → PASS; `pnpm check` → 0 errors.
- [ ] **Step 5: Commit** — `git add src/lib/api/updates.ts src/lib/updates.svelte.ts src/lib/updates.svelte.test.ts && git commit -m "feat(updates): demo state store methods"`.

### Task 3: Development section UI (dev-gated)

**Files:**
- Create: `src/lib/components/DevSettingsCard.svelte`
- Modify: `src/lib/components/SettingsPage.svelte`

**Interfaces:**
- Consumes: Task 2 store methods; `Switch` from `$lib/components/ui/switch/Switch.svelte`; `Card`.
- Produces: `<DevSettingsCard />` rendered by `SettingsPage`.

- [ ] **Step 1: Create `DevSettingsCard.svelte`** — wraps everything in `{#if import.meta.env.DEV}`; a Card titled "Development" (note: dev-only, mock data) with two `Switch`es ("Simulate update available", "Simulate update error") backed by local `let demo = $state<'available' | 'error' | null>(null)` — on → `updatesStore.demo(kind)`, off → `updatesStore.stopDemo()` — and a Button "Show release notes" → `updatesStore.showDemoNotes()`.
- [ ] **Step 2: Render it** in `SettingsPage.svelte` after the Application `Card` (import + `<DevSettingsCard />`).
- [ ] **Step 3: Verify** — `pnpm check` → 0 errors; `pnpm test` → all pass; `pnpm build` then `grep -r "Simulate update" dist/` → no match (production bundle excludes the section).
- [ ] **Step 4: Commit** — `git add src/lib/components/DevSettingsCard.svelte src/lib/components/SettingsPage.svelte && git commit -m "feat(settings): dev-only demo section"`.