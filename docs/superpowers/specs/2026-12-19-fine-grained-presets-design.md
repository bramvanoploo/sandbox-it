# Fine-Grained Protection Presets (Design)

**Date:** 2026-12-19
**Status:** approved in conversation

## Intent & why

Users should rarely have to open the permission tabs to hand-configure a sandbox. Presets today cover 2–3 combos per category; the request is more fine-grained coverage where a common combo is missing — targeted adds, not filling every category.

## Changes

1. **web-browser**: add `offline-browsing` (strict) — no internet, Downloads folder writable, mic/cam blocked. Covers paranoid offline reading.
2. **web-browser**: add `mic-only-browsing` (balanced) — open internet, microphone only (no camera). Covers calls without camera.
3. **background-service**: fix the `api-connected` placeholder — it is byte-identical to `localhost-only` today. Change it to open internet (`network.disabled: true`) and relabel "Connected Service". Id stays `api-connected` (catalog and existing profiles keep working).

No presets added to the other 7 categories: their offline↔connected pairs already cover the common combos.

## Touchpoints

- `src-tauri/src/profiles/presets.rs` — 2 new definitions + builder arms, `api-connected` config/label change.
- `scripts/build-catalog.ts` — mirror: `PRESET_IDS['web-browser']` += 2, new cases, `api-connected` case → open network.
- `src-tauri/src/profiles/presets.rs` tests — category range 2–3 → 2–4, total 21 → 23, add `api-connected` + `mic-only-browsing` to open-internet cases.
- `docs/profiles.md` — preset count 21 → 23.
- Frontend is data-driven (wizard, Overview tab, tray iterate `category.presets`) — no changes.

## Non-goals

- Composable "custom" wizard step (network × hardware × folders on the fly) — bigger change, only worth it if combos turn out to be the real gap.
- Renaming preset ids.