# Audit findings — design (approved)

Approved: the 2026-12-31 audit report plus two answers (no Apple cert — document the free route; keep macOS 26 CI optional).

## Intent

Fix every finding from the read-only repo audit, smallest change first, no new dependencies, no version bumps.

## Goals

- macOS distribution: document the quarantine workaround in the README; add a Homebrew cask and a MacPorts Portfile under `packaging/`.
- Signing: ad-hoc codesign the installed wrapper `.app` so first double-click works.
- Safety: microsecond PID start stamps on macOS; unique quarantine suffixes; fsync before rename.
- Correctness: `~/Applications` in inference detection; full-path duplicate check; catalog errors logged not hidden; `delete_profile` removes launchers; bridge Stop relay stops duplicating SIGTERM.
- CI: `lipo -info` check for the universal sidecar; note the Tahoe gap in the optional workflow.
- Repo hygiene: stop tracking generated `catalog.db`; add `catalog:build` to `beforeDevCommand`.
- Parity: one shared fixture test for catalog delta merging (TS + Rust).
- Lean: dedupe `hex_radius` between `theme.rs` and `tray_icon.rs`.

## Non-goals

- Apple Developer ID signing (no cert; documented instead).
- Promoting macOS 26 to blocking CI.
- Consolidating the TypeScript brand-logo renderer (different medium).
- Icon cache key change if the cache key already matches the resolution key (verify first).

## Branch

`fix/audit-findings`, committed per finding group. No push unless asked.
