# Backend Escape Detection & Containment — Design

Date: 2026-12-19 · Status: superseded by `2026-12-22-per-app-backends-design.md` — the mid-run detection/containment flow was removed; backends are declared per app and launch inside the sandbox from the first launch.

## Intent & why

Sandbox-It sandboxes the process the user launches. For agents whose **backend is a separate
process** — a systemd/launchd service, a daemon the frontend connects to over localhost — the
backend escapes entirely. The user sandboxes the desktop app, sees a green sandbox, and believes
the agent is contained while the backend, its shell tools, and its MCP servers roam free.

Verified live on a Linux host: `opencode-desktop` (PID A) and `opencode-cli serve --service`
(PID B) are **siblings** under `systemd --user`. The desktop connects to B over
`http://127.0.0.1:<port>`. Sandboxing A contains nothing about B. B's children include the PTY
daemon and every MCP server.

This is the same failure mode the product exists to prevent, and it is silent: the sandbox reports
success.

## Goals

1. **Detect** any sandboxed session that talks to a localhost port owned by a process that is not
   a descendant of the session — for any app, present or future, on **Linux and macOS**.
2. **Warn** clearly, before the user assumes containment.
3. **Contain** on one click: run backend and frontend inside the *same* sandbox so they share a
   network namespace and the backend becomes a child.
4. **Show** what actually runs inside the sandbox on the Overview tab — but only when that is not
   already obvious.

## Non-goals

- No automatic profile creation. Nothing is written to `~/.config/sandbox-it/profiles/` without
  consent, and the store's duplicate guard (`appId` / command basename) is not bypassed.
- No second sandbox for the backend. On Linux two sandboxes cannot talk: `--unshare-net` gives each
  its own loopback, and the proxy lives outside the sandbox so it can only reach the *host's*
  loopback. Verified — a listener in sandbox A is unreachable from sandbox B and from the host. An
  `allowedDomains` rule cannot bridge this; it would look correct and silently do nothing. (macOS
  has no netns, so two sessions *could* reach each other there — rejected anyway: two policies for
  one agent is the same false impression in a different form.)
- No content scanning. Egress to an allowed inference server remains the dominant leak; this
  feature does not address it.

## Constraints

- **Same behaviour on Linux and macOS.** Not "Linux first, macOS later" — one feature, two probes.
- Detection must not require app knowledge. Containment necessarily does.
- No new dependency. Linux uses `/proc` (std-only). macOS uses `lsof` and `ps`, both present on
  every macOS install.

## Platform asymmetry (drives the design)

The escape is not symmetric, and the probes differ because of it:

| | Linux (bubblewrap) | macOS (Seatbelt) |
|---|---|---|
| Network isolation | `--unshare-net`: own loopback | None — host network stack shared |
| Sandboxed GUI → host backend | **blocked** unless `allowLocalBinding` | **allowed** |
| Failure mode | App breaks loudly | Escape is silent |

So on Linux the escape only manifests when `allowLocalBinding` is enabled; on macOS it is the
default. macOS is the worse case, and it is also the one where detection must work without a
network namespace to read.

## Approaches

**A. Detect + warn only.** Universal, cheap, no recipes. Leaves the hole open but visible.

**B. Backend as its own sibling sandbox.** Rejected — unreachable on Linux (netns isolation,
verified); on macOS reachable but two policies for one agent is the same false impression.

**C. One sandbox, both processes (wrapper).** Backend and frontend share a netns; backend is a
child; localhost works natively. **Fully general** — no per-app knowledge, because the frontend
discovers the backend itself.

**Chosen: A + C.** Both are general. Detection ships first; containment uses the wrapper, verified
by re-running detection rather than assumed to have worked.

## Design

### 1. Detection (universal, no app knowledge)

Run after a session reaches `ready`, and on a low-frequency timer while it runs:

- Read the session process's own connection table (`/proc/<pid>/net/tcp[6]`). The session PID is
  the sidecar, which stays on the host netns, so this table shows every loopback connection made on
  the session's behalf: sandboxed apps reach host services through the loopback-parity relay socats
  and the proxy bridges — all descendants of the sidecar.
- Take `ESTABLISHED` rows whose foreign address is loopback, and attribute each to the PID holding
  its socket (`/proc/*/fd/*` → `socket:[inode]`); only rows held by a descendant count. Coexisting
  host instances never hold our sockets, so they are invisible by construction.
- Read host `/proc/net/tcp` (+ `tcp6`) for `LISTEN` rows; map each socket inode to a PID via
  `/proc/*/fd/*` (`socket:[inode]`).
- Build a parentage map from `/proc/<pid>/stat` (PPID). Walk descendants of the session PID.
- Flag any loopback connection made by a descendant whose listener is owned by a **non-descendant**
  — the backend runs outside the sandbox, reached through the relay.

**Exclusions — without these, detection cries wolf on healthy setups:**

- **The sandbox's own proxy ports.** The runtime's `socat` listeners (`localhost:3128` HTTP,
  `localhost:1080` SOCKS5) are loopback connections owned by non-descendant PIDs. Every session
  would be flagged. Exclude the session's known proxy ports.
- **Allowed inference servers.** `local-offline` points at `localhost:11434` and friends — owned by
  a host process (LM Studio, ollama), not a descendant. That is the *intended* channel, not an
  escaped backend. Exclude ports already covered by `inference_servers`.

Report per hit: port, owning PID, command line (`/proc/<pid>/cmdline`), and whether that PID is a
service-managed process.

**macOS probe (same warning, different mechanism).** Seatbelt has no per-process netns, so there
is no `/proc/<pid>/net/tcp` to read. Instead:

- `lsof -nP -F pn -iTCP -sTCP:LISTEN|ESTABLISHED` → listening and established loopback TCP sockets and owning PIDs.
- `ps -axo pid=,ppid=,comm=` → space-safe parentage map, walk descendants of the session PID.
- `KERN_PROCARGS2` via `sysctl` → full argv for detected backend processes; `launchctl` `bootout`/`bootstrap` stops/restores `KeepAlive` LaunchAgents (`SIGTERM` for plain processes).
- Flag any listener on a loopback port whose PID is not a descendant and is not excluded.
- On macOS, the containment wrapper sets `allowLocalBinding: true` so Seatbelt permits frontend↔backend loopback communication.

Because macOS shares the host network stack, the sandboxed GUI's connections to those ports are
already permitted — that is the silent case this warning exists for.

**Both platforms exclude the same two things:** the session's own proxy ports, and ports covered by
`inference_servers` (listed above).

### 2. Warning

Banner on the session/profile view: **"Backend runs outside this sandbox"** with port, PID, and
command, plus the one-click action below. Shown even if the user dismisses it — reappears per
session, never permanently silenced.

### 3. Containment (wrapper)

Relaunch as a single sandboxed command that:

1. Starts the backend (command from `/proc/<pid>/cmdline`, sanitized through the existing
   command/parameter model).
2. Waits for its port to accept.
3. Execs the frontend pointed at `http://127.0.0.1:<port>`.

Both run under one policy. On Linux they additionally share one netns, which is what makes
`http://127.0.0.1:<port>` work between them; on macOS they share the host stack, so it works there
too. The backend inherits the frontend's network rules, which is correct — both need the same
inference host.

**Port conflict — decided: stop the external service.** If the backend is already running as a
service, the sandboxed copy cannot bind the same port, so containment stops the external instance
first. Running alongside on a new port was rejected: the escaping backend keeps running unsandboxed,
so the hole stays open and the warning becomes cosmetic.

Stopping a service is the most invasive part of this feature. It must be:
- Explicitly confirmed, naming the service and what will stop.
- Reversible — restore the external instance if the sandboxed launch fails.
- Recorded in the activity log.

**Per-app wiring: none.** An earlier draft proposed a recipe table mapping each app to the flag
that points its frontend at the backend. That is dropped — per-app knowledge is high maintenance
and the user does not want it.

It turns out not to be needed. Verified in the bundled OpenCode client: the frontend discovers the
backend by **reading a state file** (`service.json`: url, pid, password), not from a CLI argument.
The backend publishes its own address; the frontend finds it. So the wrapper needs no recipe:

1. Start the backend with its original command (from `/proc/<pid>/cmdline`).
2. Wait for its port to accept.
3. Exec the frontend **unchanged** — it discovers the backend the same way it always did.

Both processes share one filesystem view inside the sandbox, so wherever the backend can write its
discovery file, the frontend can read it. If the state directory is not in the profile's writable
paths, the backend fails to start — and step 4 catches that.

**Verification replaces assumptions.** After relaunch, re-run detection. If the backend is now a
descendant, containment worked. If it is not, say so plainly: *"the backend is still running outside
the sandbox."* Never report containment that detection did not confirm.

### 4. Showing what runs inside the sandbox — Overview tab

**Overview is the right place.** It is the landing tab, it already receives `isRunning`, and it
already answers "what is this sandbox" in plain English (the Files / Network / Hardware cards).
Activity is for events, not state; a new tab would be overkill for one card.

**Show it only when it is not obvious.** A single-process sandbox — you sandboxed `opencode-desktop`
and that is all that runs — needs no explanation. Render the inventory when either:

- the sandbox contains **more than one** process of note (e.g. frontend + contained backend), or
- a **non-descendant backend was detected** (the escape case).

Otherwise render nothing. An always-present card that says "one process" is noise.

**Two separate surfaces, because they have different urgency:**

| Surface | When | Placement |
|---|---|---|
| **Escape warning** | A non-descendant backend is detected | Banner above the cards — must not be scrollable past |
| **Process inventory** | More than one process inside | Card in the Overview grid |

The warning is the thing that prevents a false sense of security; burying it in a card the user
never scrolls to would recreate the exact problem this feature exists to solve. The inventory is
informational, so a card is enough.

Both are driven by the same detection result — one `/proc`/`lsof` pass, two renderings.

### 5. Single-instance launch

One instance of an app at a time, so a sandboxed session never runs beside a host copy of the same
executable. At launch, sandbox-it scans for processes whose executable resolves to the profile's
target command (Linux: `/proc/*/exe`; macOS: `ps` pid+comm, basename fallback), excluding sandbox-it
itself and every running session's tree. Conflicts open a dialog — *Stop & start sandboxed* (SIGTERM
each match, wait ≤3s, then launch) or *Cancel*.

Backend services are deliberately not touched: the loopback-parity relay reaches them, detection
reports them truthfully, and containment stays the one-click for moving them inside.

## What's left to the builder

- Exact `/proc` parsing and inode→PID mapping; race handling when the backend restarts.
- macOS: `lsof` output parsing, and whether `lsof` needs elevated privileges for other users'
  processes (own-uid processes should be visible without sudo).
- Detection timer interval and re-check on `config_updated`.
- What counts as "more than one process of note" — the threshold for showing the inventory card.
  Counting every child (including transient shells) would make it always visible and defeat the
  point.
- Whether the Overview inventory needs the session PID streamed to the frontend, or can be computed
  on demand when the tab is shown.
- Stopping the external service: which mechanism (systemd user unit vs. bare PID), and how the
  restore-on-failure path is triggered when the sandboxed launch dies.

## Decided: containment replaces the user's launch

Containment relaunches the session into the wrapper. There is no "alongside" variant: because
containment stops the external service, the unsandboxed launch has no backend left to talk to, so a
second launch mode would be a broken option rather than a choice. Session restart matches what
custom presets already do to running sessions.