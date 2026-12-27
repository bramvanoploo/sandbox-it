# GUI File-Activity Telemetry Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make filesystem activity telemetry work for GUI presets (Display/Audio/Portals capabilities) and let the user opt out with a warning.

**Architecture:** `apply-seccomp` installs two independent seccomp filters: the USER_NOTIF **observe** filter (file syscalls → telemetry) and the **unix-block** filter (AF_UNIX → EPERM). Today the runtime skips `apply-seccomp` *entirely* when `allowAllUnixSockets` is true (which Display/Audio/Portals force), so GUI presets get neither hardening nor telemetry. The fix: give `apply-seccomp` a runtime flag to omit the unix-block filter while keeping the observer, and have `linux-sandbox-utils` run `apply-seccomp` whenever observation is wanted. sandbox-it then exposes a per-profile opt-out.

**Tech Stack:** C (static, `-lseccomp`-generated BPF), TypeScript (Bun runtime), Rust (Tauri), Svelte 5.

**Spec:** This plan implements the decision from the brainstorming exchange: "Engine change in sandbox-runtime — add an apply-seccomp mode that allows AF_UNIX but keeps the file observers, so GUI presets get file telemetry; expose an opt-out toggle in sandbox-it with the warning."

## Global Constraints

- Do not bump versions, tag, or cut a release (AGENTS.md).
- Keep `apply-seccomp` fail-open: any observation error must not wedge or break the workload (existing invariant in `apply-seccomp.c`).
- The unix-block filter must still apply whenever `allowAllUnixSockets` is false (no security regression for non-GUI presets).
- Telemetry stays best-effort/diagnostic; it must never gate a policy decision (existing invariant).
- Changes land in `../sandbox-runtime` (engine) and this repo (bundling + UI). Rebuild chain: edit `apply-seccomp.c` → `bun vendor/seccomp/build.ts` (runtime) → `pnpm build:sidecar` (copies into `src-tauri/binaries/vendor/seccomp/<arch>/`).

## Review Focus

Failure modes the engine change implies that no single task's unit test covers; each is pinned by the task named below.

1. **GUI app still launches and can reach Display/Audio/D-Bus sockets** once `apply-seccomp` (nested PID/mount ns + capability drop) runs for it. Pinned by Task 3's live launch check.
2. **AF_UNIX stays blocked for non-GUI presets** — the new flag must not accidentally widen the default. Pinned by Task 2's negative check (unix socket creation still EPERM without the flag).
3. **Opt-out actually silences file events but keeps network events** — the toggle must not drop the whole event stream. Pinned by Task 5's test.
4. **Observer never wedges the workload** when the observe socket is missing/unreachable under the new path. Pinned by Task 2's fail-open check.
5. **Activity notice no longer claims telemetry is unavailable** for capability-enabled profiles once it works. Pinned by Task 4.

---

### Task 1: `apply-seccomp` runtime flag to omit the unix-block filter

**Files:**
- Modify: `../sandbox-runtime/vendor/seccomp-src/apply-seccomp.c`

**Interfaces:**
- Consumes: existing `install_observe_filter(sp[1])` (observe filter) and the baked-in `unix_block_bpf` / `prog`.
- Produces: environment contract `SRT_ALLOW_UNIX_SOCKETS=1` → the worker skips `prctl(PR_SET_SECCOMP, …, &prog)` (unix-block) but still installs the observe filter. Unset → unchanged behavior.

- [ ] **Step 1: Add the flag check in the worker branch**

In `main()`, worker side (around the current `install_observe_filter(sp[1]); prctl(PR_SET_SECCOMP, …)` block), read `getenv("SRT_ALLOW_UNIX_SOCKETS")`. When it is set and non-empty, skip the `prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &prog)` call entirely; keep `install_observe_filter` unconditional. Leave the `_Static_assert` and `prog` definition as-is (still used when the flag is unset).

- [ ] **Step 2: Rebuild for the host arch**

Run: `cd ../sandbox-runtime && bun vendor/seccomp/build.ts`
Expected: `built …/vendor/seccomp/<arch>/apply-seccomp`, no compiler errors.

- [ ] **Step 3: Verify the two modes behave as specified**

Run a one-off check with the freshly built binary (mirrors Task 2's harness):
- Without the flag: a command doing `socket(AF_UNIX, SOCK_STREAM, 0)` fails with EPERM (unix-block still active).
- With `SRT_ALLOW_UNIX_SOCKETS=1`: the same command succeeds, and with `SRT_OBSERVE_SOCK` pointed at a listening socket the observer still emits a JSON line for a write-intent syscall.
Expected: both hold. This is the fail-open + no-regression check (Review Focus #2, #4).

- [ ] **Step 4: Commit (runtime repo)**

```bash
git -C ../sandbox-runtime add vendor/seccomp-src/apply-seccomp.c vendor/seccomp/<arch>/apply-seccomp
git -C ../sandbox-runtime commit -m "apply-seccomp: allow omitting unix-block while keeping observer"
```

---

### Task 2: Wire `linux-sandbox-utils` to run `apply-seccomp` for capability profiles

**Files:**
- Modify: `../sandbox-runtime/src/sandbox/linux-sandbox-utils.ts`
- Test: `../sandbox-runtime/test/sandbox/seccomp-filter.test.ts` (extend) or a focused new test

**Interfaces:**
- Consumes: Task 1's `SRT_ALLOW_UNIX_SOCKETS` env contract; existing `resolveApplySeccompPrefix`, `observeSocketPath`.
- Produces: `wrapWithSandbox` sets `applySeccompPrefix` even when `allowAllUnixSockets` is true, and passes `SRT_ALLOW_UNIX_SOCKETS=1` through the wrapper prefix; the observe bind + `SRT_OBSERVE_SOCK`/`SRT_ENCODED_CMD` setenv now apply in that case too.

- [ ] **Step 1: Write the failing test**

Assert that for `allowAllUnixSockets: true` with an `observeSocketPath`, the wrapped command now contains the apply-seccomp prefix AND `SRT_ALLOW_UNIX_SOCKETS`, and that `SRT_OBSERVE_SOCK` is set. (Mirror the existing `seccomp-filter.test.ts` assertion style.)

- [ ] **Step 2: Run it to verify it fails**

Run: `cd ../sandbox-runtime && bun test test/sandbox/seccomp-filter.test.ts`
Expected: FAIL (currently `applySeccompPrefix` stays undefined when `allowAllUnixSockets`).

- [ ] **Step 3: Implement the wiring**

Replace the `if (!allowAllUnixSockets) { … } else { skip }` block so that:
- `resolveApplySeccompPrefix(…)` always runs (both modes).
- When `allowAllUnixSockets` is true, prepend `SRT_ALLOW_UNIX_SOCKETS=1` to the wrapper prefix (env assignment before the binary), and log "apply-seccomp: unix-block omitted, observer retained".
- Keep the existing "binary not available" warning path.
The observe-bind block (`if (observeSocketPath && applySeccompPrefix)`) then activates automatically.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cd ../sandbox-runtime && bun test test/sandbox/seccomp-filter.test.ts`
Expected: PASS. Then run the full Linux sandbox suite: `bun test test/sandbox/` — no regressions (non-GUI path unchanged).

- [ ] **Step 5: Live GUI launch check (Review Focus #1)**

Build the sidecar (`pnpm build:sidecar` in this repo) and launch a capability-enabled profile (e.g. `pi-gui`) via the app. Confirm: app starts, reaches its display socket, and the Activity tab now receives `kind: "files"` violation entries. If the app fails to start, stop and report — the nested-namespace assumption is the plan's main risk.

- [ ] **Step 6: Commit (runtime repo)**

```bash
git -C ../sandbox-runtime add src/sandbox/linux-sandbox-utils.ts test/sandbox/
git -C ../sandbox-runtime commit -m "linux: retain observer under allowAllUnixSockets"
```

---

### Task 3: Update the sandbox-it Activity notice

**Files:**
- Modify: `src/lib/components/tabs/ActivityTab.svelte`

**Interfaces:**
- Consumes: nothing new; removes reliance on `linuxFilesTelemetryLimited`.
- Produces: the "file-block telemetry unavailable" banner no longer shows for capability-enabled Linux profiles (telemetry now works).

- [ ] **Step 1: Remove/guard the banner**

Delete the `linuxFilesTelemetryLimited` derived value and its banner block (lines ~34-39 and ~159-167). If a notice is still wanted for genuinely-unsupported hosts, keep it only for the case where the observe path is unavailable — but the default is now "telemetry works".

- [ ] **Step 2: Verify**

Run: `pnpm check` (Svelte autofixer + typecheck). Expected: clean.

- [ ] **Step 3: Commit**

```bash
git add src/lib/components/tabs/ActivityTab.svelte
git commit -m "activity: drop unavailable-telemetry banner (now works with capabilities)"
```

---

### Task 4: Per-profile opt-out for filesystem telemetry

> Semantics to confirm with the user before building: the toggle disables **filesystem** telemetry only (network/lifecycle events keep flowing), default ON, with a warning when OFF.

**Files:**
- Modify: `../sandbox-runtime/src/sandbox/sandbox-config.ts` (schema), `../sandbox-runtime/src/sandbox/sandbox-manager.ts` (skip monitor), `../sandbox-runtime/src/sandbox/linux-sandbox-utils.ts` (skip observe bind)
- Modify: this repo `src/lib/types/profile.ts`, the runtime-config builder in `src-tauri/src/profiles/store.rs`, and a tab UI (Hardware or Network, expert mode)

**Interfaces:**
- Consumes: existing `enableLogMonitor` gate in `sandbox-manager.initialize`.
- Produces: `SandboxRuntimeConfig.telemetry.filesystem?: boolean` (default true). When false, the Linux filesystem violation monitor is not started and the observe bind is skipped; network telemetry unaffected.

- [ ] **Step 1: Runtime schema + manager gate**

Add `telemetry` to the config schema. In `sandbox-manager.initialize`, when `telemetry.filesystem === false`, skip `startLinuxSandboxViolationMonitor` (Linux) so `observeSocketPath` stays undefined → `linux-sandbox-utils` emits no observe bind. Network events and `enableLogMonitor` for macOS unchanged.

- [ ] **Step 2: Thread the flag through sandbox-it**

Add `telemetry.filesystem` to the TS `profile` type and to the runtime-config builder so the flag reaches the sidecar. Expose a checkbox in expert mode with a warning: "Disabling hides file-block events from the Activity log; network and session events still appear."

- [ ] **Step 3: Test**

Runtime: a config with `telemetry.filesystem: false` produces no `kind: "files"` violations but still emits network events. sandbox-it: the toggle round-trips through save/runtime write.

- [ ] **Step 4: Verify + commit**

`pnpm check` + runtime `bun test`. Commit engine and app changes separately.

---

## Self-Review Notes

- Spec coverage: engine flag (T1), wiring (T2), notice (T3), opt-out (T4) — all four decision points covered.
- Main risk (GUI apps under `apply-seccomp` namespaces) is pinned by Task 2 Step 5, which is a hard stop if the app fails to launch.
- Task 4's exact toggle semantics (filesystem-only, default ON, warning copy) should be confirmed by the user before implementation.