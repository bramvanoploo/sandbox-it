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

Goal (agreed scope): make backend **startup failures** visible in the Activity
tab, with their own filter chip. Attribution of individual violations to a
backend process is explicitly out of scope (needs runtime-side per-process
telemetry; unreliable on Linux).

## Design

### Wrapper side (script, no new host plumbing)

The wrapper gains a failure check per backend. Each backend is launched as
before; immediately after, a `backend_failcheck` subshell sleeps ~1 s and runs
`kill -0` on the backend's PID. If the process is gone (command missing,
instant crash, fast exit), the backend's **name** is appended — one line,
shell-quoted — to a sentinel file next to the log:

```
<tmpdir>/sandbox-it-<id>.backend.log.fails
```

The temp dir is resolved once, on the host, the same way the runtime resolves
it: `CLAUDE_CODE_TMPDIR`, then `CLAUDE_TMPDIR`, then `/tmp/agents` (the
runtime reads those from the sidecar's inherited env, and the GUI spawns the
sidecar with that same env — so resolving identically here keeps host and
wrapper in step even when a shell exports those vars; trusting `$TMPDIR` alone
in the script would diverge). The wrapper embeds the resolved dir — shell-quoted,
so an unusual path cannot break the script — for its log and sentinel. That
directory exists on the **host** (the runtime creates it and includes it in
default write paths on both bwrap and seatbelt), so the sentinel is
host-readable without any runtime change. The wrapper truncates the sentinel at
startup; if the dir is somehow unwritable the check fails silently (`|| true`)
and the backend still starts — same fallback philosophy as the existing log
redirect.

Each `backend_failcheck` subshell's PID is tracked alongside the backend PIDs,
and cleanup kills both groups: a failcheck that wakes *after* the wrapper
exited (fast app exit, then relaunch) would otherwise append the dead backend's
name into the **next** session's sentinel — a false report.

Detection window: ~1 s after launch. This covers the common failure modes
(missing command, immediate crash). A backend that dies minutes later is not
reported — that is a crash-monitoring feature, deliberately out of scope. A
backend that *intentionally* exits within the window is also reported; the
entry is informational, so the user just sees it and ignores it.

### Host side (watcher thread)

Two launch entry points wire the watch, both removing any stale sentinel first
(so a previous run's entries cannot be re-reported) and spawning a watch thread
when the profile has backends:

- `launch_sandboxed` — GUI launch and tray relaunch; the daemon resolves the
  sentinel path (its env is the sidecar's env) and removes the stale file.
- `register_bridge_session` — headless `--run` launched through the GUI daemon
  (it bypasses `launch_sandboxed`; the standalone no-GUI fallback has no
  Activity store, so nothing is reportable there). Here the **CLI process**
  resolves the sentinel path — the same process that renders the wrapper, so
  its env is the one the wrapper embedded — removes the stale file before
  spawning the sidecar, and passes the path to the daemon in the bridge Hello.
  Daemon and wrapper then agree on the location even when the shells that
  launched GUI and CLI export different tmpdir vars.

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

- Rust: wrapper render test asserts the failcheck lines and failcheck PID
  tracking; sentinel reader tests cover read + truncate + control-character
  sanitising, symlink refusal (host file untouched), and the bounded read.
- Backend names must be printable: `validate_profile_before_save` rejects
  control characters (a newline in a name splits the sentinel line and can
  never match the sanitized declared name).
- Existing e2e/browser suites untouched (chip addition does not collide with
  existing exact-name selectors).

## Limitations (accepted)

- Only startup failures within ~1 s are detected.
- No per-process attribution for violations (out of scope, see above).
- Sentinel is best-effort: if the temp dir is unwritable for any reason,
  failures stay invisible (same as today).
- The standalone headless fallback (no GUI running) has no Activity store, so
  backend failures are not reported there.
- A backend that dies within the window *and* whose wrapper exits before the
  failcheck fires is not reported (cleanup kills the pending failcheck; the
  session is gone anyway).