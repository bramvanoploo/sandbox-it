# Audit Hardening Design (2026-12-18)

**Status:** implemented. Source: full-repo quality audit (9 findings) + coverage pass. This spec records the fixes so future reviewers can verify each one and not regress it.

## 1. Sidecar fd contract (sessions.rs, bridge.rs)

The sidecar receives the event channel on **fd 3** and the control channel on **fd 4** (`dup2`). Both dups must survive `pre_exec`; only leftover fds above 4 get closed.

- **Bug:** the close list closed `events_r` unconditionally. When the parent's fd layout put `events_r` at 4 (headless wrapper, and any GUI launch where a stderr pipe shifts fds), `close(events_r)` closed the *control* dup before exec — the sidecar lost its control channel.
- **Fix:** `sidecar_pipe_preexec(events_w, control_r, events_r, control_w)` in sessions.rs — one shared pre_exec body for both launch paths; closes `events_r` only `if events_r > 4`. bridge.rs imports it instead of duplicating the dance.
- **Test:** `test_sidecar_pipe_preexec_keeps_events_and_control_channels_alive` spawns `sh -c 'printf ping >&3; read -r line <&4; …'`, writes `pong` down the control pipe, asserts both lines come back over the event pipe. Parent closes its copies of the child ends after spawn (mirrors the real launch path) so the event pipe EOFs.

## 2. Credentials editor preserves unmodeled keys (PermissionsTab.svelte)

`sandbox.credentials` can carry keys the GUI doesn't model (`awsPairs`, `sigv4`, per-entry options). Saving used to rebuild the object from scratch and drop them. Save now spreads `{ ...(profile.sandbox.credentials ?? {}) }` first and only overwrites `files` / `envVars` / `allowPlaintextInject`.

## 3. Launch race: slot reserved under one lock (sessions.rs)

Two concurrent `launch_sandboxed` calls could both pass the "already running" check and orphan the first sidecar. The slot is now a placeholder inserted under the same lock that checks for an existing session; `ReservationGuard` removes the placeholder on any early-return error path, and the success path `mem::forget`s the guard after overwriting it with the real session. `stop_session` skips signalling pid 0 (placeholder).

## 4. Non-atomic profile/runtime pair (profiles/store.rs)

Profile and runtime writes are two files, not one transaction. A failed runtime write leaves the stored profile newer than the runtime config. Documented as `shortcut:` — self-heals on next save. Do not "fix" by reordering without a real transaction story.

## 5. LaunchAgent plist escaping (settings.rs)

`render_launch_agent_plist` XML-escapes the executable path (`&`, `<`, `>`). Unit-tested with a path containing `&&` and `<x>`.

## 6. macOS autostart latency

LaunchAgent registration takes effect at **next login** (no `launchctl bootstrap`); marked `shortcut:` in settings.rs. macOS behavior is untestable on Linux CI — plist content is unit-tested only.

## 7. Webview CSP (tauri.conf.json)

`csp` was `null` (no policy). Now set for production with `devCsp` allowing `ws:` for the Vite dev server:

- `default-src 'self'`
- `connect-src 'self' ipc: http://ipc.localhost` (Tauri IPC)
- `img-src 'self' data: blob:`
- `style-src 'self' 'unsafe-inline'` — required: AddAppWizard.svelte uses inline `style=` bindings
- `font-src 'self' data:`

No external fonts/URLs and no `convertFileSrc` usage in the frontend. Tauri appends nonces/hashes at compile time.

## 8. Coverage

- **Rust:** bridge.rs gained wire-protocol round-trip tests and a headless error-path test (was 0 tests). sessions.rs gained the pipe e2e test. Full suite: `cargo test` — 94 tests.
- **Frontend:** `src/lib/api/wrappers.test.ts` covers the invoke/listen/dialog wrappers in catalog/discovery/profiles/sessions API modules (was untested). Full suite: `pnpm test` — 36 tests.
- **Verification:** `pnpm catalog:validate && pnpm check && pnpm test && pnpm test:catalog && (cd src-tauri && cargo test)`.

## 9. Repo hygiene

`.opencode/` and `docs/HANDOFF.md` / `docs/CATALOG_HANDOFF.md` are gitignored and untracked (`git rm --cached`) — kept local as working notes, removed from the remote. Docs that referenced them now point at `docs/superpowers/specs/`.