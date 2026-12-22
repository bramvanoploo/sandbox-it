# Per-app declared backends — design

**Date:** 2026-12-22
**Status:** approved by Bram in conversation (2026-12-22)
**Supersedes:** the mid-run escape/containment flow from `2026-12-19-backend-escape-design.md`

## Intent and why

An app should be **fully sandboxed, or not sandboxed — from the beginning**. The user should never
see a mid-run "backend runs outside this sandbox" banner or a containment failure message. Instead of
detecting escapes at runtime and offering one-click containment, the app's profile **declares** the
backends it needs, and those launch **inside the sandbox from the first launch**.

Concrete driver: sandboxed Chrome loads the real Chrome profile, which contains the "OpenCode Browse"
extension; the extension dials the `browse serve` relay over loopback, so the relay (an external
process) got flagged as an escape. Chrome should declare the relay as a backend.

## Goals

- Profile declares backends (name + command); they launch inside the app's sandbox at launch time.
- No mid-run escape detection, banner, one-click containment, or failure message — ever.
- Reuse the existing containment wrapper machinery (it already runs backend + app in one sandbox).
- A small UI card to add/remove declared backends per app.

## Non-goals

- No port discovery or readiness probing for declared backends (the frontend discovers the backend
  itself, e.g. via a state file). The wrapper has no port-wait: declared backends are started in
  the background (killed with the app via the wrapper's trap) and pass no ports.
- No catalog/preset pre-filled backends (user adds the command themselves).
- `restart_unprotected` ignores declared backends (no sandbox at all, so nothing to contain).

## Anti-goals

- Do not keep the escape banner as a "silent log-only" fallback — the user said no message.
- Do not delete the process-tree helpers (`parentage`, `children_of`, `descendants`, `ps_process_table`,
  `comm_of`) — the single-instance launch guard and tray reuse them.

## Approaches considered

1. **Remove the feature entirely** — backends just stay outside. Rejected: user wants browse relay
   contained, and chose "declare per app".
2. **Automate containment** (detect → stop → relaunch inside, automatically). Rejected: mid-run
   stop/relaunch is exactly the fragile, message-producing flow the user wants gone; it also broke on
   single-instance forwarding.
3. **Declare backends per app** (chosen) — profile field + wrapper launch at launch time. Reliable
   (no stopping a running service, no relaunch), no message, fully inside from the first launch.

## The how

- **Schema:** `AppProfile.backends: Vec<BackendDecl>` with `BackendDecl { name, command: Vec<String> }`
  (camelCase JSON, `skip_serializing_if` empty). `command` is an argv array — no shell parsing. Frontend
  type mirrors it; the UI edits one text line, joined/split on whitespace.
- **Launch:** `launch_sandboxed` checks `profile.backends`; if non-empty it renders the
  declared-backends wrapper (backend + app in one sandbox, `allowLocalBinding` defaulted to `true`
  on macOS unless the profile set it), writes `runtime/<id>.contain.sh` at 0700, and launches via
  `launch_sandboxed_with_target`. The stored profile is never mutated (runtime-only write). Wrapper
  machinery (`render_contain_script`, `shell_quote`, `prepare_backend_wrapper`) lives in
  `sessions.rs` — it is launch machinery now, not escape machinery. The wrapper backgrounds each
  backend as its own process group (`set -m`, recording the group leader PID), runs the frontend,
  and `wait`s, with a `trap cleanup EXIT TERM INT` that kills each backend's whole group on every
  teardown path (natural exit, Stop, app quit) — no orphans on macOS Seatbelt, including backends
  that fork children. Backend stdout/stderr append to `$TMPDIR/sandbox-it-<id>.backend.log` (truncated
  per launch, `/dev/null` fallback if the path is unwritable); the runtime overrides TMPDIR to a
  granted write path on every platform, so the log always lands somewhere writable.
- **Deletion:** escape detection (`detect`, `detect_sorted`, `detect_backend_escape`), one-click
  containment (`contain_backend`, `stop_external`, `restore_external`, `ExternalStop`, `fail_containment`,
  `verify_contained`), the launchd/systemd stop helpers, `list_sandbox_processes`, the frontend
  `escape.ts` API, the OverviewTab banner + "Running inside this sandbox" inventory card, and the
  contain state/effects. `escape.rs` shrinks to process-tree helpers and is renamed `proc_tree.rs`
  (imports updated in `tray.rs`, `sessions.rs`).
- **UI:** a "Backends" card in OverviewTab (where the banner was): list entries, add (name + command
  line), remove; saves via `persistProfile` (marks the profile customized). Always visible (not
  expert-gated).
- **Docs:** update `architecture.md`, `usage.md`, `profiles.md`; mark the 2026-12-19 escape spec
  superseded.

## What's left to the builder

- Exact placement of the launch-time wrapper branch inside `launch_sandboxed` vs a helper.
- Whether the Backends card needs its own component file or stays inline in OverviewTab.
- Test placement for the schema round-trip and the declared-backend launch path.
