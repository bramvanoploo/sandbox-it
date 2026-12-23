# Test coverage sweep — design

Date: 2026-12-23 · Status: approved in conversation (Bram chose option A)

## Intent

Meaningful test coverage of the critical paths: fill the real gaps in Rust pure logic, frontend logic-bearing components, and e2e flows — without chasing coverage metrics.

## Goals

- **e2e (browser mode):** update flow (banner shows from mocked state, dismiss hides it) and settings toggles (theme, update_checks, scale) — the two newest feature areas have zero e2e coverage today.
- **Frontend:** the logic-bearing components (UpdateBanner, ParametersEditor, CommandAutocompleteInput, InferenceServersCard) get their decision logic extracted into pure functions and tested, following the house pattern (`profile-edit.test.ts` tests extracted helpers, not mounted components).
- **Rust:** real pure-logic gaps: `catalog::lookup_in_db` (seeded in-memory sqlite), `paths::uses_xdg_app_data` (app-type variants).

## Non-goals / anti-goals

- 100% line coverage or coverage tooling: tests assert behavior, not percentages.
- DOM-mount testing: no testing-library/jsdom — new deps and a new pattern the repo deliberately avoids.
- gui-mode e2e beyond the single boot test (each run compiles the app).
- Sidecar/daemon integration (`bridge.rs`, `run_headless_profile`): untestable as unit tests; left alone.

## Decisions (mine, not negotiated)

- House pattern is extract-then-test: components keep thin DOM glue; pure logic moves next to it and gets tested. Components that are pure wiring (SettingsPage → already-tested store methods, HostDiagnosticsCard has no logic) need nothing.
- e2e goes in browser mode (IPC mocked, CI-fast, baseline 14 tests green); one new spec file, `testMatch` widened.
- Rust gaps are filled only where the function is pure enough to test without a sidecar or real filesystem side effects.

## What's left to the builder

- Exact extraction shape per component (which decisions become pure fns), e2e selector choices, and whether catalog/paths need one or two cases each.