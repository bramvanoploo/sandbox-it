# Settings & About Pages Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a Settings page (interface scale 80–150%, persisted, applied instantly) and an About page (name, version, developer, GitHub links) reachable from the sidebar.

**Architecture:** A localStorage-backed Svelte 5 store follows the existing `theme.svelte.ts` pattern; scaling uses Tauri's native webview zoom (`getCurrentWebview().setZoom`); external links use `@tauri-apps/plugin-opener` `openUrl`. Both pages are new `mainView` values in `App.svelte` with sidebar entries below "System & Diagnostics".

**Tech Stack:** Tauri v2, Svelte 5 (runes), Tailwind 4, lucide icons, vitest.

**Spec:** `docs/superpowers/specs/2026-12-17-settings-about-pages-design.md`

## Global Constraints

- Scale range **0.8–1.5**, slider step **0.05**, default **1.0**; persist under localStorage key `sandbox-it.ui-scale`.
- Never commit the user's unrelated uncommitted files (`src-tauri/src/bridge.rs`, `src-tauri/src/paths.rs`, `src-tauri/src/profiles/schema.rs`, `src-tauri/src/profiles/store.rs`, `src/lib/types/profile.ts`) — `git add` by explicit path only.
- Do not bump any version.
- Match existing patterns: store shape of `ThemeStore`, sidebar bottom-button styling in `App.svelte`, `h-12` header bars, `max-w-2xl` content column.

## Review Focus

1. **App restart** → stored scale must be re-applied at startup (store `init()`); pinned by Task 1 parse tests + manual restart check.
2. **Corrupt localStorage** (`"abc"`, `"99"`) → falls back to default/clamped, never NaN zoom; pinned by Task 1 parse tests.
3. **Non-Tauri browser dev** → `setZoom` throws; store must swallow it, never crash the page; manual check.
4. **Links** must open the system browser, not an in-app webview; manual smoke (Task 4).
5. **150% scale at min window (720×480)** → UI stays usable; manual smoke (Task 5).

---

### Task 1: Scale store + pure helpers (TDD)

**Files:**
- Create: `src/lib/settings.ts` (pure helpers)
- Create: `src/lib/settings.svelte.ts` (store)
- Test: `src/lib/settings.test.ts`

**Interfaces:**
- Produces (`settings.ts`): `MIN_SCALE = 0.8`, `MAX_SCALE = 1.5`, `DEFAULT_SCALE = 1`, `clampScale(value: number): number`, `parseScale(raw: string | null): number | null`
- Produces (`settings.svelte.ts`): `settingsStore` with `scale: number`, `init(): Promise<void>`, `setScale(next: number): void`

- [ ] **Step 1: Write failing test** `src/lib/settings.test.ts` (vitest, import from `./settings`):
  - `clampScale(0.5)` → `0.8`; `clampScale(2)` → `1.5`; `clampScale(1.1)` → `1.1`
  - `parseScale('1.25')` → `1.25`; `parseScale('2')` → `1.5`; `parseScale('abc')` → `null`; `parseScale(null)` → `null`
- [ ] **Step 2: Run** `pnpm vitest run src/lib/settings.test.ts` — Expected: FAIL (module missing)
- [ ] **Step 3: Implement** `settings.ts`: `clampScale` = `Math.min(MAX_SCALE, Math.max(MIN_SCALE, value))`; `parseScale` returns `null` for null/empty/NaN input, else `clampScale(Number(raw))`.
- [ ] **Step 4: Implement** `settings.svelte.ts` store: `scale = $state(parseScale(window.localStorage.getItem('sandbox-it.ui-scale')) ?? DEFAULT_SCALE)`; `init()` calls `apply()`; `setScale(next)` = clamp → set state → persist → `apply()`; `apply()` runs `getCurrentWebview().setZoom(this.scale)` inside try/catch (no-op outside Tauri). Mirror `ThemeStore` structure.
- [ ] **Step 5: Run** `pnpm vitest run src/lib/settings.test.ts` — Expected: PASS
- [ ] **Step 6: Commit** `git add src/lib/settings.ts src/lib/settings.svelte.ts src/lib/settings.test.ts && git commit -m "feat: ui scale settings store"`

### Task 2: plugin-opener wiring

**Files:**
- Modify: `package.json` (via `pnpm add`), `src-tauri/Cargo.toml`, `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`

**Interfaces:**
- Produces: `openUrl(url: string)` available from `@tauri-apps/plugin-opener` for Task 4.

- [ ] **Step 1:** `pnpm add @tauri-apps/plugin-opener`
- [ ] **Step 2:** Add `tauri-plugin-opener = "2"` to `[dependencies]` in `src-tauri/Cargo.toml` (Rust 1.100 present; plugin needs ≥1.94).
- [ ] **Step 3:** In `src-tauri/src/lib.rs`, add `.plugin(tauri_plugin_opener::init())` right after the `tauri_plugin_dialog` line.
- [ ] **Step 4:** Add `"opener:default"` to `permissions` in `src-tauri/capabilities/default.json`.
- [ ] **Step 5: Verify** `cargo check` in `src-tauri` (PASS) and `pnpm check` (PASS).
- [ ] **Step 6: Commit** `git add package.json pnpm-lock.yaml src-tauri/Cargo.toml src-tauri/Cargo.lock src-tauri/src/lib.rs src-tauri/capabilities/default.json && git commit -m "build: add plugin-opener for external links"`

### Task 3: Settings page + navigation

**Files:**
- Create: `src/lib/components/SettingsPage.svelte`
- Modify: `src/App.svelte`

**Interfaces:**
- Consumes: `settingsStore` (`scale`, `setScale`, `init`) from Task 1.

- [ ] **Step 1:** Create `SettingsPage.svelte`: `max-w-2xl` column with one card section "Interface": heading, description ("Scale the size of all content — text, spacing, and icons. The window size stays the same."), `<input type="range" min="0.8" max="1.5" step="0.05">` bound to `settingsStore.scale` (oninput → `settingsStore.setScale(Number(e.currentTarget.value))`), a live `{Math.round(settingsStore.scale * 100)}%` readout, and a "Reset" button that calls `settingsStore.setScale(1)`.
- [ ] **Step 2:** `App.svelte`: extend `MainView` with `'settings'`; add a sidebar button (Gear icon, same classes as the diagnostics button) below it; add `{:else if mainView === 'settings'}` pane with an `h-12` header "Settings" and `<SettingsPage />` in a scrollable `p-5` content area.
- [ ] **Step 3:** In `onMount`, add `void settingsStore.init();` next to `themeStore.init()`.
- [ ] **Step 4: Verify** `pnpm check` PASS, `pnpm test` PASS.
- [ ] **Step 5: Commit** `git add src/lib/components/SettingsPage.svelte src/App.svelte && git commit -m "feat: settings page with interface scale"`

### Task 4: About page + navigation

**Files:**
- Create: `src/lib/components/AboutPage.svelte`
- Modify: `src/App.svelte`

**Interfaces:**
- Consumes: `openUrl` from Task 2; `getVersion`/`isTauri` from `@tauri-apps/api/app`.

- [ ] **Step 1:** Create `AboutPage.svelte`: card with ShieldCheck icon block, name "Sandbox-It", version line (onMount: `isTauri() ? await getVersion() : pkgVersion`, where `pkgVersion` is imported from `package.json` — `resolveJsonModule` is on), "Developed by Bram van Oploo", and two link rows opening `https://github.com/bramvanoploo/sandbox-it` (GitHub) and `https://github.com/bramvanoploo/sandbox-it/issues` (Report an issue) via `openUrl`, with ExternalLink icons.
- [ ] **Step 2:** `App.svelte`: extend `MainView` with `'about'`; add sidebar button (Info icon) below Settings; add matching pane with `h-12` header "About" and `<AboutPage />`.
- [ ] **Step 3: Verify** `pnpm check` PASS, `pnpm test` PASS.
- [ ] **Step 4: Commit** `git add src/lib/components/AboutPage.svelte src/App.svelte && git commit -m "feat: about page"`

### Task 5: Final verification

- [ ] **Step 1:** Run `pnpm test`, `pnpm check`, `cargo check` (src-tauri) — all PASS.
- [ ] **Step 2:** Manual smoke for the user: `pnpm tauri dev` → change scale, restart app (scale persists), 150% at minimum window size, click both About links (must open system browser).