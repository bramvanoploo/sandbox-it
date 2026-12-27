# Backend failure reporting in Activity

Date: 2026-12-27 · Status: implemented on branch `backend-failure-activity`

## Problem

Declared backends (Launch tab → Backends card) are started by the
declared-backends wrapper (`render_contain_script` in `src-tauri/src/sessions.rs`)
as background jobs inside the app's sandbox. Their output goes to a log inside
the sandbox TMPDIR (`$TMPDIR/sandbox-it-<id>.backend.log`) by design, so a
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
$TMPDIR/sandbox-it-<id>.backend.log.fails
```

TMPDIR is the runtime's sandbox temp dir (`/tmp/agents`, or
`CLAUDE_CODE_TMPDIR` when set — sandbox-it never sets it, so in practice
`/tmp/agents`). That directory exists on the **host** (the runtime creates it
and includes it in default write paths on both bwrap and seatbelt), so the
sentinel is host-readable without any runtime change. The wrapper truncates
the sentinel at startup; if TMPDIR is somehow unwritable the check fails
silently (`|| true`) and the backend still starts — same fallback philosophy
as the existing log redirect.

Detection window: ~1 s after launch. This covers the common failure modes
(missing command, immediate crash). A backend that dies minutes later is not
reported — that is a crash-monitoring feature, deliberately out of scope. A
backend that *intentionally* exits within the window is also reported; the
entry is informational, so the user just sees it and ignores it.

### Host side (watcher thread)

`launch_sandboxed` (the single launch funnel — GUI, tray relaunch, headless
`--run`) removes any stale sentinel before launching (so a previous run's
entries cannot be re-reported) and, when the profile has backends, spawns a
watch thread:

- every 1 s, read the sentinel; each line whose name matches a **declared
  backend** → one `record_synthetic_activity` entry: outcome `info`, kind
  `backend`, target = backend name, reason pointing at the Launch tab's
  Backends card. Lines with other names are dropped — the sentinel is
  writable from inside the sandbox, so it is not a trusted source (truncation
  of the sentinel by the sandbox remains an accepted best-effort limit).
- the sentinel is truncated after each read (consume-once).
- the thread exits when the profile leaves the sessions map (stop or exit).

No polling of the main backend log; the sentinel is the only channel.

### Frontend

- `ActivityKind` gains `'backend'` (`src/lib/types/session.ts`).
- Activity tab gains a "Backend" chip, selected by default so failures are
  found without extra clicks. No Allow/Block button on backend rows — there is
  no runtime rule to bind to; the fix is editing the declaration in the Launch
  tab.

### Tests

- Rust: wrapper render test asserts the failcheck lines; sentinel reader test
  covers read + truncate + control-character sanitising.
- Existing e2e/browser suites untouched (chip addition does not collide with
  existing exact-name selectors).

## Limitations (accepted)

- Only startup failures within ~1 s are detected.
- No per-process attribution for violations (out of scope, see above).
- Sentinel is best-effort: if `/tmp/agents` is unwritable for any reason,
  failures stay invisible (same as today).