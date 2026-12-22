# Theme-matched startup background — implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The window background at startup matches the selected theme instead of flashing white.

**Architecture:** Rust sets the native window background from theme detection in a blocking task at `setup` (never delays show). The frontend persists the last applied background and a pre-paint bootstrap script applies it before first paint.

**Tech Stack:** Tauri v2 (Rust), Svelte 5 runes, vitest, cargo test, Playwright.

**Spec:** `docs/superpowers/specs/2026-12-22-theme-startup-background-design.md`

## Global Constraints

- No new dependencies; no version bumps.
- CSP `default-src 'self'`: bootstrap must be a same-origin classic script, not inline.
- Theme colors: light `#f4f4f5`, dark `#0b0e12` (mirror `src/app.css`).

## Review Focus

- System theme changes while app closed → stale bootstrap color for one frame, self-corrects on `apply()`. Pinned by: bootstrap falls back safely (corrupt JSON test via guard).
- Unknown/legacy `theme_mode` string → must not panic; falls back to scheme default. Pinned by Rust `_` match arm test.
- Palette background that fails hex normalization → scheme default, not transparent black. Pinned by Rust test with invalid palette hex.

---

### Task 1: Rust window background at startup

**Files:**
- Modify: `src-tauri/src/theme.rs`
- Modify: `src-tauri/src/lib.rs`
- Test: `src-tauri/src/theme.rs` (`mod tests`)

**Interfaces:**
- Produces: `pub fn detect_system_theme() -> SystemTheme`; `pub fn initial_window_background(theme_mode: &str, theme: &SystemTheme) -> tauri::utils::config::Color`

- [ ] **Step 1: Write failing tests** in `theme.rs` tests:
  - modes light/dark with palette-less theme → light/dark default `Color`s.
  - `system-full` with palette background `#1a1b26` → `Color(26, 27, 38, 255)`; `#fafafa` → `Color(250, 250, 250, 255)`.
  - `system-full` without palette, `color_scheme: "dark"` → dark default.
  - `system-accent` with `color_scheme: "dark"` → dark default.
  - `system-full` with invalid palette hex → scheme default (no panic).
- [ ] **Step 2: Run** `cargo test` in `src-tauri` → FAIL (functions undefined).
- [ ] **Step 3: Implement** per spec: make `detect_system_theme` pub, add `initial_window_background` (palette background for `system-full` via `hex.parse::<Color>()`, else match on mode: light/dark fixed, everything else `color_scheme == "dark"`), wire `spawn_blocking` in `lib.rs` setup before `show()` calling `window.set_background_color(...)`.
- [ ] **Step 4: Run** `cargo test` → PASS.
- [ ] **Step 5: Commit** `src-tauri/src/theme.rs src-tauri/src/lib.rs` — "set native window background from theme at startup".

### Task 2: Pre-paint frontend bootstrap

**Files:**
- Modify: `src/lib/theme.svelte.ts`
- Create: `public/theme-bootstrap.js`
- Modify: `index.html`
- Test: `src/lib/theme.svelte.test.ts`

**Interfaces:**
- Consumes: `normalizeHexColor`, `isDarkHexColor` from `./theme-color`; `themeStore.systemTheme` (`$state`), `themeStore.mode`.
- Produces: `ThemeStore.initialBackground(): string`; localStorage key `sandbox-it-theme-bootstrap` holding `{ dark: boolean, bg: string }`.

- [ ] **Step 1: Write failing tests** in `theme.svelte.test.ts` (reset `themeStore.systemTheme = null` in beforeEach):
  - `initialBackground()` → `#f4f4f5` (system-full default, no system theme, light fallback).
  - mode `dark` → `#0b0e12`; mode `light` → `#f4f4f5`.
  - system-full + palette background `#1a1b26` → `#1a1b26`; `#fafafa` → `#fafafa`.
  - system-accent + `colorScheme: 'dark'` → `#0b0e12`.
- [ ] **Step 2: Run** `pnpm test` → FAIL.
- [ ] **Step 3: Implement** constants `LIGHT_BACKGROUND`/`DARK_BACKGROUND`, `initialBackground()` method, guarded `localStorage` persist inside `apply()` before the early return; create `public/theme-bootstrap.js` (parse stored JSON, toggle `.dark`, set `--background` when hex-valid, silent fallback); add `<script src="/theme-bootstrap.js"></script>` to `index.html` head.
- [ ] **Step 4: Run** `pnpm test` → PASS.
- [ ] **Step 5: Commit** — "apply stored theme before first paint to avoid light flash".

### Task 3: Repo gate

- [ ] **Step 1:** `cargo test` (src-tauri), `pnpm test`, `pnpm check`, `pnpm test:e2e`, `pnpm test:e2e:gui` (display available on macOS).
- [ ] **Step 2:** `ponytail-review` on the diff; fix findings.
