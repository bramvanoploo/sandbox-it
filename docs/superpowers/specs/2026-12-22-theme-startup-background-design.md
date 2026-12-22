# Theme-matched startup background — design

## Intent

When the app starts, the window shows a white (light) background for the 1–2 s it takes
the webview to load, then the real theme appears. The user wants the initial background to
match the selected theme's background color. Approved scope: also eliminate the brief light
flash between first paint and theme application.

## Root cause

1. `lib.rs` `setup()` shows the window while the webview is still loading; Tauri never sets
   the native window background → default white.
2. After the page paints, `app.css` uses the light default (`--background: #f4f4f5`) until
   `settingsStore.init()` → `themeStore.init()` → `apply()` switches to the theme.

## Approaches considered

- **Rust-only, async detection:** set the native window background from theme at startup in
  a blocking task (never delays `show()`). Fixes phase 1; rejected as incomplete alone
  because the post-paint light flash remains.
- **Frontend bootstrap only:** rejected — cannot fix the pre-paint native phase.
- **Chosen: both.** Rust sets the native background early; the frontend persists the last
  applied background and a pre-paint bootstrap script applies it before first paint.

## Design

### Rust (phase 1)

- `theme.rs`: `detect_system_theme` becomes `pub`; new
  `initial_window_background(theme_mode: &str, theme: &SystemTheme) -> Color` mirrors the
  frontend resolution: `light` → `#f4f4f5`, `dark` → `#0b0e12`, `system-full` → palette
  `background` when present else scheme default, `system-accent`/unknown → scheme default.
- `lib.rs` `setup`: `spawn_blocking` loads settings, detects the theme, calls
  `window.set_background_color(...)`. Window shows immediately; color lands in <50 ms on
  macOS/Omarchy. Known limit: on systems without omarchy/kde config the D-Bus fallback can
  take ~1 s, so the white phase can persist that long — no worse than today.

### Frontend (phase 2)

- `theme.svelte.ts`: `initialBackground(): string` (palette background for system-full,
  else light/dark default); `apply()` persists `{ dark, bg }` to
  `localStorage['sandbox-it-theme-bootstrap']` (guarded, best-effort).
- `public/theme-bootstrap.js`: classic script in `index.html` `<head>` (CSP `default-src
  'self'` allows same-origin scripts; inline scripts are blocked) reads the stored value and
  sets the `.dark` class + inline `--background` before first paint. Corrupt/missing storage
  falls back to defaults. Stale cache self-corrects on first `apply()`.

## Non-goals

- Runtime theme switches do not update the native background (webview is opaque after paint).
- No new dependencies; no changes to the theme store's public behavior.

## Tests

- Rust: mapping tests for all four modes incl. palette backgrounds and scheme fallback.
- Frontend: `initialBackground` cases (light, dark, system-full palette dark/light,
  system-accent scheme). Gate: cargo test, pnpm test, pnpm check, e2e (browser + gui).
