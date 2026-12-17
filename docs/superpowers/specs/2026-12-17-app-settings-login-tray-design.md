# Design: App Settings — Start on Login, Start Hidden, Close to Tray

**Date:** 2026-12-17 · **Status:** approved in chat (approach + design)

## Intent & Why

Make Sandbox-It a persistent background companion for sandboxed apps. Today, closing the window exits the app and `RunEvent::Exit` kills GUI-launched sessions. Users want the GUI (and its running sandboxed apps) to persist in the tray, optionally start at login, and optionally start without showing a window.

## Goals

1. Three toggles on the Settings page in a new **"Application"** card:
   - **Start on login** — launch Sandbox-It automatically when you sign in.
   - **Start hidden** — start tray-only, no window.
   - **Close to tray** — closing the window keeps Sandbox-It (and running apps) in the background.
2. Settings persisted in `~/.config/sandbox-it/settings.json`, readable by the Rust side at startup (localStorage can't serve that).
3. Close-to-tray: intercept the main window's close request, hide instead; the process and its GUI sessions keep running. Tray menu already provides Open/Quit.
4. Start hidden: window created hidden; shown at setup unless the setting is on. If tray init fails, still show the window (no UI at all otherwise).
5. Start on login (Linux/WSL2): write/remove the standard XDG autostart file `~/.config/autostart/sandbox-it.desktop` as a side effect of the toggle.

## Non-Goals

- macOS autostart — Phase 2 per `docs/HANDOFF.md`; the toggle is hidden on macOS (`isMacOS` already exists in App.svelte).
- Tray redesign — existing `src-tauri/src/tray.rs` is reused as-is.
- Single-instance enforcement — auto-start + manual launch can produce two instances; known limitation, out of scope.
- UI scale — already shipped; stays in localStorage (frontend-only concern).

## Constraints

- Linux/WSL2 first (repo AGENTS.md); no Windows.
- Don't touch committed-uncommitted WIP files; commit by explicit path; no version bump.
- Hyprland does not auto-run `~/.config/autostart` (GNOME/KDE/XFCE do); the standard file is written regardless — Hyprland users wire it into `exec-once` themselves. WSLg honors autostart only when a DE session sources it.

## Approaches Considered

1. **Rust-owned `settings.json` + two commands (get/set)** — chosen: readable at startup, single source of truth, no new dependency.
2. `tauri-plugin-store` — same outcome, extra dependency; rejected.
3. localStorage synced into Rust — fragile ordering at startup; rejected.

## Decisions (user-approved in chat)

- Switches (existing shadcn `Switch` component), applied immediately, no Save button (desktop-hig: immediate binary toggles).
- Row anatomy: title + one-line muted subtitle left, switch right.
- Close-to-tray off = current behavior (exit kills GUI sessions).
- `settings.json` shape: `{ start_on_login, start_hidden, close_to_tray }`, all default `false`.
- Autostart implementation per platform: Linux/WSL2 XDG file; macOS deferred.

## Left to the Builder

Command names/signatures, desktop-file fields, where close interception lives, and test coverage.