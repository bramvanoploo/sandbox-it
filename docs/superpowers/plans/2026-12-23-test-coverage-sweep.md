# Test Coverage Sweep Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement task-by-task. Steps use checkbox (`- [ ]`) syntax.

**Goal:** Meaningful coverage of critical paths: e2e for update flow + settings toggles (browser mode), pure-logic extraction + tests for four logic-bearing components, Rust tests for catalog lookup and paths app-type.

**Architecture:** House pattern is extract-then-test (no DOM mounting, no new deps). e2e uses `@srsholmes/tauri-playwright` mocks: `emitMockEvent(page, name, payload)` simulates Rust emits; `getCapturedInvokes(page)` asserts invoke traffic. Rust tests use in-memory sqlite / pure fns.

**Tech Stack:** Vitest, cargo test, Playwright (browser mode), svelte-check.

**Spec:** `docs/superpowers/specs/2026-12-23-test-coverage-sweep-design.md`

## Global Constraints

- No new dependencies; no DOM-mount testing; no coverage tooling.
- gui-mode e2e untouched (single boot test); `bridge.rs` left alone (untestable as unit).
- Component behavior must not change: extraction moves logic, DOM glue calls the helper.
- Baseline: 14 browser e2e pass, 137 vitest, 195 cargo, svelte-check 0.

## Review Focus

- Fixtures `get_app_settings` mock lacks `update_checks` → banner would never show in e2e; Task 1 adds `update_checks: true`.
- Dismiss in browser mode: store relies on the Rust emit; e2e must `emitMockEvent` the dismissed state (established pattern, ui.spec.ts:29).
- Extraction must keep behavior identical; svelte-check + vitest green after each.

---

### Task 1: e2e update flow + settings toggles (browser mode)

**Files:**
- Modify: `e2e/fixtures.ts`
- Create: `e2e/updates.spec.ts`
- Modify: `playwright.browser.config.ts`

**Interfaces:**
- Consumes: `createTauriTest` mocks, `emitMockEvent`, `getCapturedInvokes`, fixtures globals.

- [ ] **Step 1: Extend fixtures** — `get_app_settings` mock gains `update_checks: true` (and any other missing AppSettings fields — compare with the real `AppSettings` type). Add mocks: `get_update_state` → `{ status: 'available', current: '0.4.1', latest: '0.4.2', selfUpdate: false, htmlUrl: 'https://github.com/bramvanoploo/sandbox-it/releases', error: null, dismissed: false }`; `dismiss_update`, `start_update`, `mark_notes_seen` → undefined; `get_post_update_state` → `{ needsOverlay: false, version: '0.4.1', notes: '', htmlUrl: 'https://github.com/bramvanoploo/sandbox-it/releases' }`; `set_app_settings` → merged settings echo; `'plugin:opener|open_url'` → null.
- [ ] **Step 2: Write `e2e/updates.spec.ts`** — read `ui.spec.ts` for interaction style and `App.svelte` nav to reach Settings. Tests:
  1. Banner shows: boot → banner visible with `0.4.2` (exact text from UpdateBanner markup).
  2. Dismiss hides: click the banner's dismiss control → `emitMockEvent(page, 'sandbox-it://update-state', { ...dismissed: true state })` → banner gone; `getCapturedInvokes` contains `dismiss_update`.
  3. Settings toggles: navigate to Settings → toggle "Check for updates" → captured invoke `set_app_settings` with `update_checks: false`; change theme select → `set_app_settings` with new `theme_mode`.
- [ ] **Step 3: Widen `testMatch`** in `playwright.browser.config.ts` to `['ui.spec.ts', 'updates.spec.ts']`.
- [ ] **Step 4: Run** `pnpm test:e2e` → all pass (14 + 3).
- [ ] **Step 5: Commit** — `git add e2e/ playwright.browser.config.ts && git commit -m "test(e2e): update flow and settings toggles"`.

### Task 2: Rust catalog lookup + paths app-type tests

**Files:**
- Modify: `src-tauri/src/catalog.rs` (tests), `src-tauri/src/paths.rs` (tests)

- [ ] **Step 1: Read** existing catalog tests (4) and `lookup_in_db` + `CatalogLookupQuery`/`ResolvedCatalogApp` shapes; read `uses_xdg_app_data` and existing paths tests.
- [ ] **Step 2: Catalog test** — in-memory sqlite (`Connection::open_in_memory`), create the catalog schema the lookup expects, seed rows; assert match → `Some` with expected fields, miss → `None`. Skip any part needing the real catalog DB.
- [ ] **Step 3: Paths test** — `uses_xdg_app_data` per `AppType` variant (read the function's rule; test each branch).
- [ ] **Step 4: Run** `cargo test` → all pass.
- [ ] **Step 5: Commit** — `git commit -m "test(catalog,paths): lookup and app-type coverage"`.

### Task 3: Frontend logic extraction + tests (svelte-file-editor subagent)

**Files:**
- Modify: `src/lib/components/UpdateBanner.svelte`, `src/lib/updates.svelte.ts`, `src/lib/updates.svelte.test.ts`
- Modify: `src/lib/components/ParametersEditor.svelte` + new `src/lib/components/parameters-editor.ts` + `parameters-editor.test.ts`
- Modify: `src/lib/components/CommandAutocompleteInput.svelte` + extracted pure logic (sibling module + test)
- Modify: `src/lib/components/InferenceServersCard.svelte`, `src/lib/inference.ts`, `src/lib/inference.test.ts`

**Interfaces:**
- `bannerVisible(updateChecks: boolean, state: UpdateState): boolean` in `updates.svelte.ts`.
- Pure row ops for ParametersEditor (`updateRow`, `addRow`, `removeRow` equivalents) in `parameters-editor.ts`.
- Keydown/selection decision logic for CommandAutocompleteInput as a pure fn.
- `probeAll(entries, probe)` in `inference.ts` (probe injectable).

- [ ] **Step 1: UpdateBanner** — move the `visible` `$derived` logic to `bannerVisible(updateChecks, state)`; component calls it; tests: idle hidden, available shown, dismissed hidden, update_checks off hidden, error shown.
- [ ] **Step 2: ParametersEditor** — extract the three array transforms to `parameters-editor.ts`; component maps props through them; tests cover replace/splice/filter on sample rows.
- [ ] **Step 3: CommandAutocompleteInput** — read the component; extract the pure keydown→selection decision (which option a key selects, what `applyValue` produces); tests pin arrow/enter/escape decisions.
- [ ] **Step 4: InferenceServersCard** — extract `probeAll(entries, probe)` fan-out (order preserved, per-entry failure → unreachable); tests with a fake probe; component uses the real api as probe.
- [ ] **Step 5: Verify** — svelte-file-editor runs svelte-autofixer on every touched `.svelte`; caller runs `pnpm check` + `pnpm vitest run` → green.
- [ ] **Step 6: Commit** — `git commit -m "test(components): extract and cover decision logic"`.

### Task 4: Full verification

- [ ] **Step 1:** `pnpm vitest run` (all), `cargo test`, `pnpm check`, `pnpm test:e2e`, `pnpm build` + grep dist for "Simulate update" (still absent).
- [ ] **Step 2:** Report totals; no commit unless a fix was needed.