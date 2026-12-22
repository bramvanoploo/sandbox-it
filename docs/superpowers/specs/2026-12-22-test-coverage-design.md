# Test coverage: unit + e2e (GUI and sandbox)

**Date:** 2026-12-22 · **Status:** approved by Bram ("Do it")

## Intent and why

The project has 170 Rust unit tests and 66 vitest tests, but **zero e2e tests**. The core
machinery — declared-backends wrapper → sidecar → Seatbelt/bwrap → backend lifecycle — has only
ever been verified by hand (and the hand-verification found a real orphaning bug). Bram wants the
complete project covered by unit and e2e tests, including the actual GUI.

## Goals

1. Fill behavioral unit gaps (not a coverage metric): bridge headless success path, sessions
   launch/stop paths, frontend logic modules that lack tests.
2. A headless CLI e2e harness: throwaway profile → `sandbox-it --run` → real sidecar + real
   sandbox → assert backend starts, backend *and children* die on exit, exit code propagates,
   wrapper is 0700, backend log lands.
3. GUI e2e via **tauri-playwright**: `browser` mode (headless Chromium + mocked IPC, CI-fast) and
   `tauri` mode (real webview via socket bridge): app boots, profiles render, launch button
   produces a session, tray count updates; native screenshot attached on failure.
4. One npm script per mode (`test:e2e`, `test:e2e:gui`).

## Non-goals

- Coverage percentages / chasing every line.
- Windows (project is Linux/macOS/WSLg only).
- Tray-icon clicking (native, not webview — tray state asserted via app state instead).
- Exhaustive Svelte component tests (behavior gaps only).

## Constraints

- Production builds unaffected: the playwright plugin sits behind an `e2e-testing` cargo feature.
- tauri-playwright is third-party; e2e-only dependency (devDependencies + optional Rust feature).
- Headless harness must skip gracefully when the sidecar binary isn't built.

## Approaches

- **GUI tooling:** plain Playwright can't attach to a Tauri native window. tauri-playwright
  gives Playwright's API in `browser`/`tauri`/`cdp` modes from one test file; `tauri` mode works
  on macOS, Linux and WSLg. Chosen over the official WebdriverIO + tauri-driver path: tauri-driver
  is in maintenance mode, API is older, and tauri-playwright keeps everything in one tool.
- **Headless harness:** a Rust integration test reusing the app's own sidecar resolution, so it
  exercises the same code path the GUI launch uses. Chosen over a shell script: assertions in Rust
  match the existing test suite and process-inspection helpers (`proc_tree.rs`).
- **Unit gaps:** chosen by risk (what can break), filled as found during implementation.

## What's left to the builder

- The exact unit-gap list, found by reading each module while writing tests.
- Harness placement details (integration test file vs script; skip conditions).
- tauri-playwright config specifics (window label `main`, socket path, dev URL).