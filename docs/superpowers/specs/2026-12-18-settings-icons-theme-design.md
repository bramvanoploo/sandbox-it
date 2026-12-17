# Design: Settings Consolidation, App Icons, Theme Move, Context Menu Off

**Date:** 2026-12-18 · **Status:** approved in chat (approach, no-migration variant)

## Intent & Why

Four polish items that make the app feel finished:

1. `settings.json` becomes the **single home** for all settings, so users can tweak any setting with a text editor. Today scale lives in localStorage and theme mode in localStorage — neither is readable by the user or the Rust side.
2. Show **real application icons** where the system has them; fall back to a category-matched icon when none exists, so the sidebar/wizard/detail views never show blank or broken slots.
3. The **theme selector belongs on the Settings page** ("that's where I'd expect it"), not in the Diagnostics header.
4. **Disable the browser's native right-click menu** — this is a desktop app, not a web page.

## Goals

1. `AppSettings` gains `scale` (number, default 1) and `theme_mode` (default `system-full`); both localStorage persistence paths are deleted. Server-side sanitization on **load and set**: scale clamped to 0.8–1.5, `theme_mode` must be one of the four valid modes else default (hand-edited files are trusted input).
2. New command `get_app_icon(name) -> Option<String>` resolving a freedesktop icon name to a **data URL** (svg preferred, png fallback) from the standard icon theme dirs, with a backend cache. Frontend `AppIcon` shows the image and falls back to a **lucide icon matched to the app category** when the name is missing or the image fails. Shown in: sidebar profile rows, wizard installed-apps list, app detail header. macOS: fallback only (icns rendering deferred).
3. Theme select + "detected source" badge move from the Diagnostics header to a new **Appearance** card on the Settings page; persistence rides on goal 1.
4. One `contextmenu` → `preventDefault()` listener on mount kills the native menu app-wide; keyboard copy/paste still works.

## Non-Goals

- Migration of existing localStorage scale/theme values (pre-release; one-time reset to defaults is acceptable — user approved no-migration).
- macOS icon rendering (icns → PNG conversion), icon picker/editor, a custom context menu.
- Theme detection logic (`theme.rs`) — untouched; only where the selector lives and how mode persists changes.

## Decisions (user-approved in chat)

- Data URLs, not `convertFileSrc` — no asset-protocol scope configuration needed.
- `themeStore` stays the CSS applier; its `mode` becomes a getter/setter delegating to `settingsStore` (single source of truth).
- `setAppSetting` widens its value type to `boolean | string | number`.
- Fallback icons keyed by the nine `AppCategory` values.
- Icon search: recursive walk of `$XDG_DATA_HOME/icons`, each `$XDG_DATA_DIRS/icons` entry, and `/usr/share/pixmaps`, depth-capped, svg before png, size-capped; misses cached too.

## Constraints

- Linux/WSL2 first (repo AGENTS.md); never commit the user's WIP files; no version bumps.
- `AppSettings` keeps `#[serde(default)]`; new fields rely on a manual `Default` impl (scale 1.0, theme `system-full`) so partial files parse.

## Left to the Builder

Search-order details, cache shape, exact fallback icon per category, component API, test coverage.