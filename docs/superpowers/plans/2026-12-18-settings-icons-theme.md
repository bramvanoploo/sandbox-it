# Settings Consolidation, Icons, Theme Move, Context Menu — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make `settings.json` the single home for all settings (scale + theme mode join the three toggles), show real app icons with category-matched fallbacks, move the theme selector to the Settings page, and disable the native right-click menu.

**Architecture:** `AppSettings` gains `scale` and `theme_mode`, sanitized server-side on load and set (hand-edited files are trusted input). Both localStorage persistence paths are deleted; `themeStore` delegates mode to `settingsStore`. A new backend command resolves freedesktop icon names to data URLs (cached); a frontend `AppIcon` falls back to a per-category lucide icon. The theme select moves from the Diagnostics header to an Appearance card on Settings. One `contextmenu` preventDefault listener kills the native menu.

**Tech Stack:** Tauri v2 (Rust), Svelte 5 runes, lucide icons, vitest, cargo test.

**Spec:** `docs/superpowers/specs/2026-12-18-settings-icons-theme-design.md`

## Global Constraints

- Settings file: `~/.config/sandbox-it/settings.json` via `paths::config_dir()` (unchanged). New keys: `scale` (default 1.0), `theme_mode` (default `system-full`).
- Sanitization: scale clamped to `MIN_SCALE..MAX_SCALE` (0.8–1.5); `theme_mode` must be `system-full | system-accent | light | dark`, else `system-full`. Applied on load AND on set.
- No localStorage migration (user-approved); localStorage reads/writes for scale and theme mode are deleted.
- Icon search is Linux/unix only; macOS returns `None` (fallback icons only).
- Never commit the user's WIP files (`src-tauri/src/bridge.rs`, `paths.rs`, `profiles/schema.rs`, `profiles/store.rs`, `src/lib/types/profile.ts`); add files by explicit path. No version bumps.
- No new crate dependencies (base64 is hand-rolled + tested).

## Review Focus

1. Hand-edited `settings.json` with out-of-range scale or invalid theme_mode → sanitized, app launches. (Task 1 tests)
2. `set_app_settings` with bad scale/theme sanitizes before persisting. (Task 1 test)
3. Icon name found in a temp theme dir → data URL; missing name → `None`; path-traversal name → `None`. (Task 2 tests)
4. Theme mode and scale changes persist through `settings.json`; nothing written to localStorage. (Task 3 tests)
5. Theme selector present on Settings page, gone from Diagnostics header. (Diff read)
6. `contextmenu` prevented app-wide; keyboard copy/paste untouched. (Smoke)

---

### Task 1: Backend — scale & theme_mode in AppSettings

**Files:**
- Modify: `src-tauri/src/settings.rs`
- Test: inline `#[cfg(test)] mod tests` in `settings.rs`

**Interfaces:**
- `AppSettings` becomes `{ start_on_login: bool, start_hidden: bool, close_to_tray: bool, scale: f64, theme_mode: String }`; keep `#[serde(default)]` on the struct; replace the derived `Default` with a manual impl (`scale: 1.0`, `theme_mode: "system-full"`) so partial files parse with sane values.
- `fn sanitize(settings: &mut AppSettings)` — clamps scale, validates theme_mode against the four valid values. Called in `load_settings_from` (after parse) and in `set_app_settings` (before save).
- Commands keep their signatures; serialization stays snake_case.

- [ ] **Step 1: Write failing tests** (inline):
  - `round_trip_preserves_all_fields` — save all five values, load, equal.
  - `out_of_range_scale_is_clamped` — load file with `scale: 5.0` → 1.5; `scale: 0.1` → 0.8.
  - `invalid_theme_mode_falls_back_to_default` — `theme_mode: "neon"` → `system-full`.
  - `partial_file_gets_sane_defaults` — file with only the three bools → scale 1.0, theme `system-full`.
- [ ] **Step 2: Run `cargo test settings`** — expect FAIL on new tests.
- [ ] **Step 3: Implement** struct change, manual `Default`, `sanitize`, call sites.
- [ ] **Step 4: Run `cargo test settings`** — expect PASS; then `cargo test --lib` full suite.

---

### Task 2: Backend — icon resolution command

**Files:**
- Create: `src-tauri/src/icons.rs`
- Modify: `src-tauri/src/lib.rs` (`pub mod icons;` + register `get_app_icon`)
- Test: inline tests in `icons.rs`

**Interfaces:**
- `fn base64_encode(bytes: &[u8]) -> String` — standard alphabet, no padding surprises; tested against `"foobar"` → `"Zm9vYmFy"` and empty input.
- `fn find_icon_file(name: &str, dirs: &[PathBuf]) -> Option<PathBuf>` — validates name (alnum, `-`, `_`, `+`, `.` only; empty/`..` → None); walks each dir recursively, depth ≤ 3, skips dot-dirs; prefers `.svg` over `.png` (first svg in dir order, else first png).
- `fn icon_data_url(name: &str, dirs: &[PathBuf]) -> Option<String>` — reads the found file, skips files > 2 MiB, returns `data:image/svg+xml;base64,…` or `data:image/png;base64,…`.
- `#[tauri::command] pub fn get_app_icon(name: String) -> Option<String>` — `#[cfg(target_os = "linux")]` builds dirs from `$XDG_DATA_HOME/icons` (default `~/.local/share/icons`), each `$XDG_DATA_DIRS` entry (colon-split), `/usr/share/icons`, `/usr/share/pixmaps`; caches results (hit AND miss) in a `Mutex<HashMap<String, Option<String>>>`. Non-Linux: `None`.

- [ ] **Step 1: Write failing tests**: base64 vectors; temp dir with `theme/scalable/apps/foo.svg` + `theme/48x48/apps/foo.png` → svg wins; png-only case; depth-4 file missed; traversal name `"../../etc/passwd"` → None; unknown name → None; oversize file → None.
- [ ] **Step 2: Run `cargo test icons`** — expect FAIL.
- [ ] **Step 3: Implement** per Interfaces; register module + command.
- [ ] **Step 4: Run `cargo test icons`, then `cargo check`.**

---

### Task 3: Frontend — stores, types, context menu

**Files:**
- Modify: `src/lib/settings.ts`, `src/lib/settings.svelte.ts`, `src/lib/theme.svelte.ts`, `src/App.svelte`
- Test: `src/lib/settings.svelte.test.ts` (+ new `src/lib/theme.svelte.test.ts` if cleaner)

**Interfaces:**
- `AppSettings` (TS) gains `scale: number; theme_mode: ThemeMode` (import `ThemeMode` from `./types/sandbox`); `DEFAULT_APP_SETTINGS` gains `scale: 1, theme_mode: 'system-full'`.
- `settingsStore`: delete `STORAGE_KEY`/`readStoredScale`/localStorage writes; `get scale()` returns `appSettings.scale`; `setScale(next)` → `void this.setAppSetting('scale', clampScale(next))`; `setAppSetting(key, value: boolean | string | number)` (optimistic + revert, unchanged).
- `themeStore`: `get mode()` returns `settingsStore.appSettings.theme_mode`; `setMode(next)` → optimistic `settingsStore.setAppSetting('theme_mode', next)` then `this.apply()`; `init()` no longer reads localStorage; App.svelte calls `settingsStore.init()` first, then `themeStore.init()`.
- `App.svelte` onMount: `window.addEventListener('contextmenu', (e) => e.preventDefault())`.

- [ ] **Step 1: Write failing tests**: scale test rewritten invoke-based (`setScale(1.25)` → `set_app_settings` with clamped scale + defaults; init applies zoom from loaded scale); theme test: `setMode('dark')` persists `theme_mode: 'dark'` and `mode` reflects it; revert test covers a string value.
- [ ] **Step 2: Run `pnpm test`** — expect FAIL on new assertions.
- [ ] **Step 3: Implement** store/type changes + App.svelte listener + init order.
- [ ] **Step 4: Run `pnpm test`, `pnpm check`.**

---

### Task 4: Frontend UI — AppIcon, usage sites, theme card move

**Files:**
- Create: `src/lib/app-icons.ts` (fallback map + testable helpers), `src/lib/components/AppIcon.svelte`
- Modify: `src/App.svelte` (sidebar rows, detail header, remove theme select from Diagnostics header), `src/lib/components/SettingsPage.svelte` (Appearance card), `src/lib/components/wizard/AddAppWizard.svelte` (installed-apps rows)
- Test: `src/lib/app-icons.test.ts`

**Interfaces:**
- `app-icons.ts`: `CATEGORY_FALLBACK_ICONS: Record<AppCategory, LucideSvelteComponent>` for the nine categories (ai-agent→Sparkles, web-browser→Globe, audio-production→Music, video-creative→Film, productivity-chat→MessageSquare, system-utility→Wrench, desktop-utility→AppWindow, cli-tool→Terminal, background-service→Server); `resolveIconCache: Map<string, string | null>` module-level.
- `AppIcon.svelte`: props `{ icon?: string | null, category: AppCategory, class?: string }`; on mount with an icon name → `invoke('get_app_icon')`, cached; renders `<img>` when resolved, fallback lucide icon otherwise; `onerror` on img → fallback. Fallback size/color: `text-muted-foreground`, size from `class`.
- Sidebar rows show `AppIcon icon={item.icon} category={item.category}` before the name; wizard rows use `suggestCategoryForApp(app)?.id ?? 'desktop-utility'`; detail header shows it beside the profile name.
- SettingsPage gains an **Appearance** card containing the moved theme `<select>` + `themeStore.sourceLabel` badge; `themeOptions` moves there; Diagnostics header keeps only Re-check.

- [ ] **Step 1: Write failing test**: `app-icons.test.ts` — every `AppCategory` has a fallback entry; unknown/undefined category resolves to a defined fallback component.
- [ ] **Step 2: Run `pnpm test`** — expect FAIL.
- [ ] **Step 3: Implement** map + component + three usage sites + card move.
- [ ] **Step 4: Run `pnpm test`, `pnpm check`; run svelte-autofixer on touched `.svelte` files (via svelte-file-editor subagent rules).**

---

### Task 5: Verification & ledger

- [ ] `pnpm test` (all green), `pnpm check` 0 errors/warnings, `cargo test --lib` all green, `cargo check` clean.
- [ ] `git status` shows only the user's five WIP files (+ new untracked feature files); commit by explicit path per task.
- [ ] Ledger: `.superpowers/sdd/2026-12-18-settings-icons-theme/progress.md` — task lines + rulings.
- [ ] Whole-branch review via external free model (strata can't host subagents); fix Critical/Important, note Minor.