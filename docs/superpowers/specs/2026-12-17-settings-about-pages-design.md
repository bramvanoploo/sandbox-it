# Settings & About Pages — Design

Date: 2026-12-17 · Status: approved by Bram in conversation ("Sounds great. Go for it")

## Intent & Why

Two new pages reachable from the sidebar:

1. **Settings** — home for application-wide settings. First setting: interface scale
   (content size, not window size). Structured so more settings land as sections;
   tabbed layout is a future refactor when it grows, not now.
2. **About** — app name, version, developer credit, links to the GitHub repo and
   issue tracker.

## Goals / Non-goals

- **Goals:** scale all content 80–150% with instant apply + persistence; About page
  with working external links; settings page extensible by adding sections.
- **Non-goals:** tabs in Settings (not needed yet); moving the theme selector;
  resizing the window; scaling the sidecar or sandboxed apps.

## Approaches

- **Scaling mechanism:** native webview zoom via `getCurrentWindow().setZoom()`.
  Scales text, spacing, icons uniformly, behaves like browser zoom, keeps the
  window size. Rejected: root font-size scaling (explicit px values like
  `text-[11px]` don't scale) and CSS `zoom` on `<html>` (breaks `h-screen`
  layout: viewport units don't shrink with zoom).
- **Persistence:** localStorage, following `src/lib/theme.svelte.ts` (small
  `$state` store, read at startup, applied immediately). Rejected: a Rust
  config store — overkill for one UI pref.
- **Navigation:** two new sidebar entries under the existing "System &
  Diagnostics" slot, switching `mainView` in `App.svelte`. Rejected: About
  nested inside Settings — Bram asked for an About page.
- **External links:** `@tauri-apps/plugin-opener` (`openUrl`), which opens in the
  user's default browser. Requires the crate in Cargo.toml, plugin registration
  in lib.rs, and `opener:allow-open-url` in capabilities/default.json. Rejected:
  `window.open` — Tauri v2 does not route it to the default browser.

## Decided details

- Scale range **80%–150%**, 5% steps, default **100%**, live percent readout,
  reset button. Applied immediately on change; re-applied at startup.
- Version via Tauri `getVersion()`; fallback to `package.json` version in
  non-Tauri dev.
- Developer credit: **Bram van Oploo** (matches Cargo.toml author).

## Left to the builder

- Exact layout/styling of both pages, consistent with existing surfaces
  (header bar + `max-w-*` content column, card sections).
- A small test for the pure scale helpers (clamp/parse), following the
  existing vitest pattern (`theme-color.test.ts`).