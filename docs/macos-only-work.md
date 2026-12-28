# macOS-only work

Status updated after live verification on **Intel x86_64 macOS 15.8.4 (Sequoia)**.

Repos: `sandbox-it` (this repo, Tauri GUI) and `../sandbox-runtime` (the `srt` engine).
Design doc: `docs/superpowers/specs/2026-12-19-backend-escape-design.md`.

> Note: the escape-detection flow described below was later replaced by
> declared backends (see `docs/usage.md`); this log records the original
> implementation and its hardware verification.

---

## Completed & verified on hardware

1. **Runtime macOS test suite (item 3):**
   - `../sandbox-runtime`: `npm run build && bun test` — **896 pass, 294 Linux-only skip, 1 known macOS XNU test-harness difference** (`test/sidecar-shutdown.test.ts` sends `SIGSTOP` then `SIGTERM`, which macOS XNU delivers immediately instead of queuing until `SIGKILL`).
   - All 5 `macos-*.test.ts` files: **44 pass, 1 skip, 0 fail** (`open -g -a Finder .` fails outside sandbox in this environment).
2. **Sidecar build, signing & version (item 5):**
   - `./scripts/build-sidecar.sh` reads `version` from `../sandbox-runtime/package.json` and embeds it via `--define process.env.SRT_EMBEDDED_VERSION` (`--check-env` reports the embedded runtime version — currently `"version":"0.10.1"` — instead of `"0.0.0"`).
   - Builds both `x86_64` and `aarch64`, `lipo`s into `srt-sidecar-universal-apple-darwin`, ad-hoc signs cleanly (`codesign -dv`), and passes live `--events-fd` Seatbelt smoke testing.
3. **macOS escape detection, process inventory & containment (items 1 & 2):**
   - Implemented in `src-tauri/src/escape.rs` using `lsof -nP -F pn -iTCP -sTCP:LISTEN|ESTABLISHED`, space-safe `ps -axo pid=,ppid=,comm=`, `KERN_PROCARGS2` argv reading via `sysctl`, `lsof -a -p <pid> -d cwd -Fn`, and `launchctl list` / `print` (`bootout`/`bootstrap` for `KeepAlive` LaunchAgents, `SIGTERM` for plain processes).
   - Containment wrapper sets `allowLocalBinding: true` on macOS so Seatbelt allows frontend↔backend loopback communication.
   - Note: unprivileged `lsof` only sees the current user's processes; other users' listeners are not reported.
4. **Additional macOS bugs & polish fixed:**
   - Chromium/Electron `--proxy-server` hint on macOS resolves the runtime's ephemeral `HTTP_PROXY` port at exec time via `/bin/sh` instead of hardcoding Linux's `:3128` (`sessions.rs`, `bridge.rs`, `escape.rs`).
   - Single-instance launch guard (`sessions.rs`): `parse_ps_pid_ppid_comm` preserves spaces in macOS `.app` executable paths, and `is_sandboxed_comm` matches on basename and includes `sandbox-exec`.
   - `.icns` & `Assets.car` icon handling (`icons.rs`, `macos_discovery.rs`): fixed `IEND` 4-byte CRC slice, added `/usr/bin/sips` PNG fallback for non-PNG `.icns` tiles (verified on `Tabby.app`), switched wrapper `.icns` export to `iconutil -c icns`, and added `NSWorkspace` JXA fallback for `Assets.car`-only apps (verified on `Calendar.app`).
   - Dock reopen (`lib.rs`): handles `RunEvent::Reopen` when `has_visible_windows: false`.
   - Minimal Finder/Dock `PATH` (`paths.rs`, `discovery.rs`, `inference.rs`): appends `/opt/homebrew/bin`, `/usr/local/bin`, `/opt/local/bin`, `~/.local/bin`, and `~/.cargo/bin`.
   - Theme accent color (`theme.rs`): reads `defaults read -g AppleAccentColor`.
   - App-data write paths (`profiles/store.rs`, `sessions.rs`): `XDG_*_HOME` isolation for CLI/TUI profiles; automatic `~/Library/{Application Support,Caches,Preferences}/...` `allowWrite` entries in the runtime config for native macOS GUI `.app` profiles.
   - Autostart (`settings.rs`): removed leftover Linux `APPIMAGE` check and added best-effort `launchctl bootout` on disable.
   - TUI/CLI wrapper launcher (`macos_launcher.rs`): uses `open -a "${SANDBOX_IT_TERMINAL:-Terminal}" run.command` instead of `osascript` to avoid Automation TCC prompts and allow custom terminals.
   - Zero Rust compiler warnings on macOS.
5. **macOS Seatbelt capabilities & platform UX (item 7):**
   - Added `allowBrowserProcess` (enabled on `web-browser` presets), `allowAppleEvents`, `enableWeakerNetworkIsolation`, `allowProcessSignals`, and `network.allowMachLookup` to `schema.rs`, `profile.ts`, `preset-diff.ts`, `HardwareTab.svelte`, and `NetworkTab.svelte`.
   - Adapted platform copy/visibility in `HardwareTab.svelte`, `NetworkTab.svelte`, `CredentialsTab.svelte` (note: file `mask` degrades to `deny` on macOS), and `FilesTab.svelte`.
6. **CI workflows (item 6):**
   - Added `.github/workflows/test.yml` in `sandbox-it` (Ubuntu + `macos-15-intel`).
   - Re-enabled `macos-15-intel` in `../sandbox-runtime/.github/workflows/integration-tests.yml`.

---

## Remaining interactive-only follow-ups

- **Manual TCC mic/camera prompt check:** requires clicking "Allow" on the native macOS permission dialog in an interactive GUI session with `audioCapture`/`videoCapture` enabled under `sandbox-exec`.
- **Self-hosted runner registration (optional):** if hosted `macos-15-intel` runners hit GitHub queue timeouts, switch the workflow `runner:` label to a self-hosted MacBook runner.

## Out of scope here

WSL2/Windows work (no Apple hardware angle) and Linux-only features.