# Update-demo development section — design

Date: 2026-12-23 · Status: approved in conversation (Bram)

## Intent

Demo the update-notification surfaces — in-app banner, tray badge dot + menu item, error banner, release-notes overlay — on demand with mock data, from a dev-only section on the settings page, with nothing reaching production builds.

## Goals

- A "Development" section on the settings page, rendered only in dev builds (`import.meta.env.DEV`).
- Toggles: simulate *update available* · simulate *update error* · *release-notes overlay* demo.
- Fake states flow through the existing `set_and_emit` path, so banner and tray light up together.
- The real 5-min poller pauses while a demo is active; toggling off restores the real check.
- Production builds: the section is not rendered, and the Rust demo commands refuse at runtime (`cfg!(debug_assertions)`).

## Non-goals / anti-goals

- Demo state persisted anywhere: in-memory only, gone on restart, never written to `settings.json`.
- Demoing real download/install: mock states are inert.
- A general dev-tools framework: one section, three fixed toggles.

## Approaches

- **Inject a fake `UpdateState` via a dev command through `set_and_emit` (chosen)** — every surface that consumes state lights up; no per-surface plumbing. Rejected: frontend-only per-surface mocks (the tray is Rust-side and would need duplicated state).
- **Production exclusion by build profile (chosen)** — `pnpm tauri dev` is the debug profile (dev UI on, `debug_assertions` on); production is the reverse. No env var, no config that could leak. Rejected: env var (extra surface), runtime-only check (the UI would still render).
- **Overlay demo frontend-only (chosen)** — the overlay renders from `PostUpdateState` held in the store; a dev-only mock object needs no Rust command and no GitHub fetch. Rejected: arming `notes_seen_version` (needs cache mutation plus a real fetch).

## Decisions (mine, not negotiated)

- Demo-available uses `self_update: false` with a mock version and the real releases URL, so its Update button takes the normal non-self-update path (opens the release page) — harmless and exercises the fallback path.
- Poller pause: one flag in `updates.rs`; `run_check` returns early while it is set.
- Toggling off clears the flag and re-runs the real check immediately.

## What's left to the builder

- Exact placement of the section inside the settings page, naming, and test granularity (pure demo-state construction in Rust; store demo method in Vitest).