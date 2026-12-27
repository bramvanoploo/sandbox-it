# Backend failure reporting in Activity

Date: 2026-12-27 · Status: implemented on branch `backend-failure-activity`

## Problem

Declared backends (Launch tab → Backends card) are started by the
declared-backends wrapper (`render_contain_script` in `src-tauri/src/sessions.rs`)
as background jobs inside the app's sandbox. Their output goes to a log in the
sandbox temp dir (`<tmpdir>/sandbox-it-<id>.backend.log`) by design, so a
broken declaration is silent: the app launches without the backend and nothing
tells the user. A backend's *violations* already surface in Activity, but
mixed indistinguishably with the app's own (activity entries carry no process
attribution), so they cannot be filtered as "backend" events.

Goal (agreed scope): make backend **unexpected exits** visible in the Activity
tab, with their own filter chip. Attribution of individual violations to a
backend process is explicitly out of scope (needs runtime-side per-process
telemetry; unreliable on Linux).

## Design

### Wrapper side (script, no new host plumbing)

The wrapper monitors each backend continuously via a `run_backend` helper
function. Each backend is started in the background inside its own
process-group runner; `run_backend` waits on the backend PID for the entire
session lifetime and appends the backend's **name** — one line, shell-quoted —
to a sentinel file next to the log if it exits unexpectedly while the frontend
is still running:

```
<tmpdir>/sandbox-it-<id>.backend.log.fails
```

The temp dir is resolved once, on the host, the same way the runtime resolves
it: `CLAUDE_CODE_TMPDIR`, then `CLAUDE_TMPDIR`, then `/tmp/agents` (the
runtime reads those from the sidecar's inherited env, and the GUI spawns the
sidecar with that same env — so resolving identically here keeps host and
wrapper in step even when a shell exports those vars; trusting `$TMPDIR` alone
in the script would diverge). The wrapper embeds the resolved dir — shell-quoted,
so an unusual path cannot break the script — for its log and sentinel. Both the
GUI launch path and `--run` ensure the sentinel's parent directory exists before
spawning the sidecar (so it remains writable even when `filesystem.disabled: true`
skips runtime directory setup). The wrapper truncates the sentinel at startup;
if the dir is somehow unwritable the write fails silently (`|| true`) and the
backend still starts — same fallback philosophy as the existing log redirect.

On clean shutdown (when the frontend exits or the session is stopped),
`cleanup()` sends `SIGTERM` to each `run_backend` runner before terminating its
process group. The runner's signal trap sets `stopping=1`, forwards `SIGTERM`
to the backend, and exits 0 without writing to the sentinel — preventing false
reports on normal teardown.

This covers both immediate startup failures (missing command, instant crash)
and mid-session crashes occurring after the first second. A backend that
*intentionally* exits while the frontend keeps running is also reported; the
entry is informational, so the user just sees it and ignores it.

### Host side (watcher thread)

Two launch entry points wire the watch, both removing any stale sentinel first
(so a previous run's entries cannot be re-reported) and spawning a watch thread
when the profile has backends:

- `launch_sandboxed` — GUI launch and tray relaunch; the daemon resolves the
  sentinel path (its env is the sidecar's env) and removes the stale file.
- `register_bridge_session` — headless `--run` launched through the GUI daemon
  (it bypasses `launch_sandboxed`). Here the **CLI process** resolves the
  sentinel path — the same process that renders the wrapper, so its env is the
  one the wrapper embedded — ensures the parent dir exists, removes the stale
  file before spawning the sidecar, and passes the path to the daemon in the
  bridge Hello (defaulting to the daemon's resolved path if omitted by an older
  client). Daemon and wrapper then agree on the location even when the shells
  that launched GUI and CLI export different tmpdir vars.
- Standalone no-GUI fallback — ensures the sentinel's parent dir exists and
  removes any stale file before launching `srt-sidecar`; after exit, reads and
  filters the sentinel and prints failed backend names to stderr.

The watcher:

- every 1 s, read the sentinel. The file is sandbox-writable, so it is treated
  as hostile: opened `O_NOFOLLOW` (a sandboxed symlink must not redirect host
  writes), required to be a regular file (a FIFO would block the watcher), and
  read bounded to 4 KiB. Consumption unlinks the name when something was read
  (unlink never follows symlinks; the wrapper recreates the file on its next
  append). Invalid UTF-8 is consumed lossily instead of retried every poll.
  Each line whose name matches a **declared backend** (both sides sanitized the
  same way) → one `record_synthetic_activity` entry: outcome `info`, kind
  `backend`, target = backend name, reason pointing at the Launch tab's
  Backends card. Lines with other names are dropped — the sentinel is not a
  trusted source (truncation of the sentinel by the sandbox remains an accepted
  best-effort limit).
- the sentinel is consumed per read (consume-once).
- the thread is keyed on the **session id**, not the profile id, so a
  stop+relaunch inside the poll window ends the old watcher at once instead of
  leaking it with a stale name list.

No polling of the main backend log; the sentinel is the only channel.

### Frontend

- `ActivityKind` gains `'backend'` (`src/lib/types/session.ts`).
- Activity tab gains a "Backend" chip, selected by default so failures are
  found without extra clicks. No Allow/Block button on backend rows — there is
  no runtime rule to bind to; the fix is editing the declaration in the Launch
  tab.

### Tests

- Rust: wrapper render test asserts `run_backend` and `pids+=($!)`; end-to-end
  tests cover instant death, delayed crash (>1 s), and clean shutdown ignoring
  healthy backends killed by `cleanup()` (without mutating process-global env
  vars); sentinel reader tests cover read + unlink + control-character
  sanitising, symlink refusal (host file untouched), and the bounded read.
- Backend names must be printable: `validate_profile_before_save` rejects
  control characters (a newline in a name splits the sentinel line and can
  never match the sanitized declared name).
- Existing e2e/browser suites untouched (chip addition does not collide with
  existing exact-name selectors).

## Limitations (accepted)

- No per-process attribution for violations (out of scope, see above).
- Sentinel is best-effort: if the temp dir is unwritable for any reason,
  failures stay invisible (same as today).
- In the standalone headless fallback (no GUI running), failures are printed
  to stderr after the process exits rather than streamed to an Activity store.