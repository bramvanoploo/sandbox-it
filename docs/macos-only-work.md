# macOS-only work

Things that can only be implemented, verified, or fixed on Apple hardware. Use this doc as the
context for a working session on a MacBook; each item is self-contained enough to hand to a fresh
agent with a one-line prompt ("work through item N in docs/macos-only-work.md").

**Hardware note:** a 2018 MacBook Pro is Intel x86_64 and caps at macOS Sequoia 15.x (no macOS 26).
Everything below must work on x86_64; anything requiring a newer OS can't be checked here.

**Why this list exists:** the backend-escape feature (detect + warn + contain processes the sandbox
talks to but doesn't contain) is designed for both platforms but only implemented on Linux. macOS
CI jobs are disabled in both repos, so essentially no macOS code path has ever run in automation.

Repos: `sandbox-it` (this repo, Tauri GUI) and `../sandbox-runtime` (the `srt` engine).
Design doc: `docs/superpowers/specs/2026-12-19-backend-escape-design.md`.

---

## 1. Escape detection on macOS (the main gap) — HIGH

`src-tauri/src/escape.rs` is Linux-only (`/proc`). On macOS the escape is the *default* case —
Seatbelt has no network namespace, so a sandboxed app's loopback connections to an external backend
already work silently. Detection must exist here more than anywhere.

Implement the probe from the design doc (§ "macOS probe"), behind the same result shape:

- `lsof -nP -iTCP -sTCP:LISTEN` → listening ports + owning PIDs.
- `ps -o pid=,ppid=,comm=` → parentage map; walk descendants of the session PID.
- Flag loopback listeners whose PID is a non-descendant and not excluded.
- Same exclusions as Linux: proxy ports (3128/1080) and `inference_servers` ports.

Unverified questions to settle on hardware (listed in the design doc too):

- Exact `lsof` output format: column widths, IPv4 vs IPv6 loopback spellings (`127.0.0.1` vs `*:port`
  vs `[::1]`), and what a sandboxed process's listeners look like.
- Does `lsof` see other users' listeners without elevation? (sandbox-it runs unprivileged; if not,
  decide whether misses are acceptable — probably yes, document it.)
- `ps` `comm` field can contain spaces — parse from the right, like the Linux `stat` parser does.

End-to-end check: launch a session under `sandbox-exec`, start a sibling backend on a loopback port,
confirm the hit is reported and exclusions suppress healthy cases. Then wire the existing frontend
banner (already built, polls `detect_backend_escape`) — it should light up unchanged.

## 2. Containment on macOS — HIGH

The wrapper design (start backend inside sandbox → wait for port → exec frontend) is platform-neutral,
but the "stop the external service" step needs hardware verification:

- Is the external backend a launchd-managed service (KeepAlive → killing it auto-restarts it) or a
  plain user process? `launchctl print` / `launchctl list` on the real machine decides.
- If launchd-managed: stopping must survive the restart semantics (bootout vs kill), and restore must
  be exact. This is the irreversible-ish part — get it right before shipping.
- Re-run detection after relaunch to verify containment (never assume it).
- macOS shares the host network stack, so `http://127.0.0.1:<port>` between wrapper processes works
  without a shared netns — verify anyway, since Seatbelt's default outbound rule is
  `localhost:<muxPort>` only unless `allowLocalBinding` is set (see runtime spec §3).

## 3. Run the runtime's macOS test suite on hardware — HIGH

`../sandbox-runtime/test/sandbox/macos-*.test.ts` — 47 assertions across 5 files — have **never run
in CI** (macOS jobs disabled in `integration-tests.yml`, comment says re-add once runner capacity is
stable). On the MacBook:

- `bun test test/sandbox/macos-seatbelt.test.ts` (read/write bypass prevention, move prevention)
- `macos-allow-local-binding.test.ts`, `macos-apple-events.test.ts`, `macos-process-signals.test.ts`,
  `macos-pty.test.ts`
- Any failures are real bugs in shipped code, not test flakiness — triage them.
- While there: run the full `npm test` on macOS to see which Linux-gated tests skip cleanly vs fail.

## 4. sandbox-it's own macOS code paths — MEDIUM

All untested on hardware (release.yml builds a universal app+dmg but runs no tests):

- `src-tauri/src/macos_launcher.rs` (374 lines): wrapper `.app` bundle, Info.plist, icns copy.
  Verify: bundle launches from Finder/Dock, appears in LaunchServices/Spotlight, icon shows, and
  `open` vs direct exec behaves. Check Gatekeeper doesn't quarantine the locally-generated bundle.
- `src-tauri/src/macos_discovery.rs` (381 lines): parse real `/Applications` bundles, category
  mapping sanity against actual installed apps.
- `src-tauri/src/theme.rs` macOS branch: `defaults read -g AppleInterfaceStyle` dark/light detection.
- `src-tauri/src/inference.rs` macOS branch: `/Applications` checks for LM Studio/Jan/GPT4All/Splash.

Quick pass: launch one real GUI app (Safari or Notes) sandboxed and one agent app; confirm window,
clipboard, audio, and dark-mode theme all behave.

## 5. Sidecar build and signing on hardware — MEDIUM

`scripts/build-sidecar.sh` cross-builds `bun build --compile` for both darwin targets and lipo's them
into a universal binary, then `codesign --force --sign -`. The comment notes bun's appended payload
invalidates signatures and arm64 refuses unsigned binaries.

- Build the sidecar on the MacBook; confirm the universal binary runs on x86_64.
- Confirm `codesign -dv` on the final binary and that the bundled app launches with the sidecar
  (spawn succeeds, not killed by AMFI).

## 6. Re-enable macOS CI — MEDIUM (do last, once 1–5 pass)

- `../sandbox-runtime/.github/workflows/integration-tests.yml`: macOS matrix entries are commented
  out. The blocker was hosted-runner acquisition failures; the MacBook can be a self-hosted runner
  (x86_64, matches the disabled `macos-15-intel` entry) — that's the stable fix the comment wants.
- `sandbox-it` has no test CI at all (release.yml only). Add at least `cargo test` + `npm test` on
  push; the flaky `test_sidecar_pipe_preexec_keeps_events_and_control_channels_alive` in
  `sessions.rs` is worth a look while there.

## 7. Capability gaps to decide — LOW

- `allowAppleEvents` exists in the runtime (`SandboxRuntimeConfig`) but sandbox-it's
  `CapabilitiesConfig` (`src-tauri/src/profiles/schema.rs`) has no field for it. Decide: expose it
  in the UI, or leave it out deliberately. If apps under sandbox need to script other apps
  (AppleScript/`lsopen`), it's currently unreachable.
- TCC: microphone/camera capabilities grant `com.apple.tccd` mach lookup at the runtime level, but
  whether the *user still gets a macOS permission prompt* under sandbox-exec is unverified — check on
  hardware with audio/video capture enabled. If TCC prompts break under Seatbelt, that's a documented
  limitation, not a bug to fix here.
- `enableWeakerNetworkIsolation` (trustd/configd) is in the runtime spec but absent from sandbox-it —
  same expose-or-skip decision.

## Out of scope here

WSL2/Windows work (no Apple hardware angle), Linux-only features, and the containment wrapper's
Linux path (done except final live verification of stop/restore).