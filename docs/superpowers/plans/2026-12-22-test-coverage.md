# Test coverage (unit + e2e, GUI and sandbox) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Cover the project with unit tests for behavioral gaps plus two e2e layers: a headless CLI harness that exercises the real sandbox path, and tauri-playwright GUI tests (browser mode for CI, tauri mode for the real app).

**Architecture:** Unit gaps filled where logic can break (Rust sessions helpers, frontend API wrappers). The headless harness is a Rust integration test that drives `run_headless_profile` against the real sidecar + Seatbelt/bwrap and asserts backend lifecycle by process inspection. GUI e2e uses `@srsholmes/tauri-playwright`: `browser` mode mocks IPC against the vite dev server; `tauri` mode drives the real webview via the socket bridge, plugin gated behind an `e2e-testing` cargo feature.

**Tech Stack:** cargo test, vitest, @playwright/test + @srsholmes/tauri-playwright, tauri-plugin-playwright (feature-gated).

**Spec:** `docs/superpowers/specs/2026-12-22-test-coverage-design.md`

## Global Constraints

- Linux (all WMs/DEs) + WSL2/WSLg first, then macOS; no Windows.
- Production builds unaffected: the playwright plugin sits behind the `e2e-testing` cargo feature.
- Never bump versions or cut releases.
- TDD: failing test first, then minimal code.
- Throwaway e2e artifacts (profiles, runtime files, logs) are cleaned up; use unique ids.

## Review Focus

1. Backend children orphaned on exit — Task 3 asserts zero leftover backend processes after the run (the bug hand-testing found).
2. Harness polluting the user's real profile store — Task 3 uses a unique profile id and deletes profile/runtime/log in cleanup; a leftover fails the test.
3. e2e plugin leaking into production builds — Task 4 verifies `cargo build` with default features compiles with the plugin cfg'd out.
4. GUI tests hanging without a display — Task 4's tauri mode waits for the socket with a timeout and attaches a native screenshot on failure.
5. Mocked IPC drifting from real command names — Task 5 mocks only the exact command strings the UI invokes (`lookup_catalog_app`, etc.), asserted against the api modules.

---

### Task 1: Rust unit gaps — `format_host_port` and `prepare_app_data_env`

**Files:**
- Modify (tests only): `src-tauri/src/sessions.rs` (tests module)

**Interfaces:**
- Consumes: `sessions::format_host_port(host: &str, port: u16) -> String`; `sessions::prepare_app_data_env(profile_id: &str, app_type: AppType, cmd: &mut Command)`; `paths::uses_xdg_app_data(app_type) -> bool`.
- Produces: nothing (tests only).

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn test_format_host_port_brackets_bare_ipv6() {
    assert_eq!(format_host_port("fe80::1", 8080), "[fe80::1]:8080");
    assert_eq!(format_host_port("127.0.0.1", 3128), "127.0.0.1:3128");
    assert_eq!(format_host_port("[fe80::1]", 80), "[fe80::1]:80");
}

#[test]
fn test_prepare_app_data_env_branches_on_app_type() {
    // Pick one app type where uses_xdg_app_data is true and one where it is
    // false (check paths::uses_xdg_app_data); the false case must set no
    // XDG_* vars; the true case sets XDG_DATA_HOME under app_data_dir(id).
    // Use a unique profile id ("unit-appdata-<pid>") and remove the created
    // dir afterwards.
}
```

- [ ] **Step 2: Run** `cargo test --manifest-path src-tauri/Cargo.toml test_format_host_port test_prepare_app_data_env` — the second test may pass immediately if the branch is already correct; that is fine (it pins behavior). Confirm both compile and pass.
- [ ] **Step 3: No implementation expected** — these functions exist; the tests pin them. If a test fails, fix the function (root cause).
- [ ] **Step 4: Commit** `git add src-tauri/src/sessions.rs && git commit -m "test: pin format_host_port and prepare_app_data_env"`

---

### Task 2: Frontend API wrapper tests — catalog, custom-presets, discovery

**Files:**
- Create: `src/lib/api/catalog.test.ts`, `src/lib/api/custom-presets.test.ts`, `src/lib/api/discovery.test.ts`

**Interfaces:**
- Consumes: `catalogApi.lookup(query)` → `invoke('lookup_catalog_app', { query })`; `customPresetsApi.*`; `discoveryApi.*` (read each module for exact method names).
- Produces: nothing (tests only).

- [ ] **Step 1: Write the failing tests** — for each module: `vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }))`, call each exported method, assert the exact command name, args object, and that the resolved value passes through. Mock return values are fixture data shaped like the real payloads (catalog entry, preset list, discovery progress).
- [ ] **Step 2: Run** `pnpm vitest run src/lib/api` — new tests pass; existing 66 still pass.
- [ ] **Step 3: Commit** `git add src/lib/api/*.test.ts && git commit -m "test: cover catalog, custom-presets and discovery api wrappers"`

---

### Task 3: Headless CLI e2e harness (real sandbox path)

**Files:**
- Create: `src-tauri/tests/sandbox_e2e.rs`

**Interfaces:**
- Consumes: `env!("CARGO_BIN_EXE_sandbox-it")` (bin is `sandbox-it`); `sandbox_it_lib::bridge::run_headless_profile(id) -> i32`; `sandbox_it_lib::paths::profiles_dir()`; `sandbox_it_lib::sidecar::resolve_sidecar_path_headless() -> Result<PathBuf, String>`.
- Produces: nothing (test harness).

- [ ] **Step 1: Write the test**

Profile: unique id `e2e-<pid>`, `appType: "cli"`, frontend `/bin/bash -c 'exit 7'`, one backend `/bin/bash -c 'echo e2e-backend-started; sleep 300'`. Write it to `profiles_dir()/<id>.json`.

Assertions, in order:
1. `resolve_sidecar_path_headless()` Err → `eprintln!` skip message + return (no panic) — harness runs only when the sidecar is built.
2. Wrapper file `runtime/<id>.contain.sh` exists at 0700 after the run renders it.
3. `run_headless_profile(&id)` returns `7` (exit code propagates through wrapper's `wait`).
4. Backend log (`$TMPDIR`-injected `${TMPDIR:-/tmp}/sandbox-it-<id>.backend.log`, TMPDIR overridden by runtime to a granted path — locate via the runtime settings file) contains `e2e-backend-started`.
5. **Orphan check:** scan `ps -ax -o command=` (both macOS and Linux have ps) for `sleep 300` — zero matches. This is the bug hand-testing found; it must fail if the wrapper regresses to leader-only kill.
6. Cleanup: delete profile json, runtime settings + wrapper, backend log. Assert none remain.

- [ ] **Step 2: Run** `cargo test --manifest-path src-tauri/Cargo.toml --test sandbox_e2e -- --nocapture` — passes live on macOS (sidecar already built). On a machine without the sidecar, it skips with the message.
- [ ] **Step 3: Commit** `git add src-tauri/tests/sandbox_e2e.rs && git commit -m "test: headless e2e harness for the real sandbox path"`

---

### Task 4: tauri-playwright setup + tauri-mode GUI smoke

**Files:**
- Modify: `src-tauri/Cargo.toml`, `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`, `package.json`
- Create: `playwright.config.ts`, `e2e/gui.spec.ts`

**Interfaces:**
- Consumes: `tauri-plugin-playwright` (crates.io; docs say `0.1` — verify with `cargo add`), `@srsholmes/tauri-playwright` (npm, 0.4.1), `createTauriTest(config)` with `TauriTestConfig { devUrl: 'http://localhost:1420', tauriCommand, mcpSocket? }`. Window label is default `main` (tauri.conf.json has no label).
- Produces: `e2e-testing` feature; plugin registered behind `#[cfg(feature = "e2e-testing")]` in `lib.rs` with `PluginConfig::new().window_label("main")`; capability `"playwright:default"` in `capabilities/default.json`.

- [ ] **Step 1: Cargo feature + plugin registration** — add `[features] e2e-testing = ["tauri-plugin-playwright"]` and optional dep; register in `lib.rs` behind the cfg. Add `"playwright:default"` to `capabilities/default.json` permissions.
- [ ] **Step 2: Verify production build unaffected** — `cargo build --manifest-path src-tauri/Cargo.toml` (default features) compiles clean, zero warnings.
- [ ] **Step 3: npm deps** — `pnpm add -D @playwright/test @srsholmes/tauri-playwright && pnpm exec playwright install chromium`.
- [ ] **Step 4: playwright.config.ts** — one project `gui` running `e2e/gui.spec.ts` in tauri mode: `tauriCommand` spawns the app with the feature. Determine the exact command empirically: try `pnpm tauri dev --features e2e-testing` first (vite starts via beforeDevCommand); if the CLI doesn't forward `--features`, use `cargo tauri dev --features e2e-testing` or a pre-built `cargo tauri build --debug --no-bundle --features e2e-testing` binary. Record the working command in the config.
- [ ] **Step 5: Write the smoke test** — `createTauriTest` fixture, tauri mode: app launches, main window shows the profile list (assert a known profile name or the app shell renders), native screenshot attached on failure (fixture default).
- [ ] **Step 6: Run** `pnpm exec playwright test` — the real app launches on macOS and the assertion passes. If the socket bridge doesn't connect within the timeout, debug the plugin registration before proceeding.
- [ ] **Step 7: Commit** `git add src-tauri/Cargo.toml src-tauri/src/lib.rs src-tauri/capabilities/default.json package.json pnpm-lock.yaml playwright.config.ts e2e/ && git commit -m "test: tauri-playwright setup with real-GUI smoke test"`

---

### Task 5: Browser-mode UI tests (mocked IPC, CI-fast)

**Files:**
- Modify: `playwright.config.ts`
- Create: `e2e/ui.spec.ts`

**Interfaces:**
- Consumes: browser mode (`devUrl: 'http://localhost:1420'`, `ipcMocks` keyed by exact command names from `src/lib/api/*`); playwright `webServer` to start vite.
- Produces: headless UI tests runnable in CI without the native app.

- [ ] **Step 1: Add the browser project** — `webServer: { command: 'pnpm dev', url: 'http://localhost:1420' }`, mode `browser`, `ipcMocks` for the commands the flow under test invokes (profiles list, launch session, session list). Mock values are fixture data. Add npm scripts: `"test:e2e": "playwright test --project=gui"`, `"test:e2e:ui": "playwright test --project=browser"`.
- [ ] **Step 2: Write the tests** — app shell renders profiles from mocked data; clicking Launch on a profile produces a session row (mocked invoke resolves); activity/tray count label reflects mocked session counts. Assert against the exact DOM the UI renders (read the component for selectors; prefer roles/text).
- [ ] **Step 3: Run** `pnpm exec playwright test --project=browser` — headless, passes.
- [ ] **Step 4: Run the full suite** — `pnpm exec playwright test` (both projects) and `cargo test` + `pnpm vitest run` all green.
- [ ] **Step 5: Commit** `git add playwright.config.ts e2e/ package.json && git commit -m "test: browser-mode UI e2e with mocked IPC"`

---

## Execution handoff

Native execution recommended: tasks 4 and 5 depend on Task 3's harness knowledge and on each other's config, strata subagents would queue on an external model, and the plan carries every decision.