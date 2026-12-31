# Architecture

Sandbox-It is a **Tauri v2** desktop app: a Rust backend plus a Svelte 5 / TypeScript / Tailwind CSS v4 frontend (shadcn-svelte components). It never implements OS sandboxing itself — all enforcement is delegated to the `@bramvanoploo/sandbox-runtime` engine through a compiled headless sidecar.

## The sidecar

`scripts/build-sidecar.sh` compiles the runtime's `src/cli.ts` with `bun build --compile` into `src-tauri/binaries/srt-sidecar-<target-triple>`, bundled by Tauri as an `externalBin`, and embeds the runtime version from `../sandbox-runtime/package.json` via `--define process.env.SRT_EMBEDDED_VERSION` so `--check-env` reports the actual runtime version. On macOS it compiles both darwin triples and `lipo`s them into `srt-sidecar-universal-apple-darwin` for the universal app bundle, ad-hoc signed. On Linux it also copies the vendored `apply-seccomp` helper to `src-tauri/binaries/vendor/seccomp/<arch>/`, resolved relative to the sidecar binary at runtime.

The GUI talks to the sidecar over its CLI contract:

- `srt-sidecar --check-env [--settings <path>]` — JSON environment report: dependency errors/warnings, host environment (display server, audio daemon, GPU/video devices, userns restriction, WSL version), resolved capability warnings. Powers the **System & Diagnostics** page.
- `srt-sidecar --settings <config.json> [--events-fd <fd>] [--control-fd <fd>] -- <command…>` — launches the app inside the sandbox.
  - `--events-fd` streams NDJSON events: `ready`, `violation` (network / filesystem / seccomp), `config_updated` / `config_error`, `exit`.
  - `--control-fd` accepts full `SandboxRuntimeConfig` updates to hot-swap network rules in a running session (used by the on-the-fly allow/deny buttons).

Native launchers invoke `sandbox-it --run <profile-id>`, which bridges into the GUI tray host (starting it hidden via `--hidden` if no daemon socket is running) and falls back to running `srt-sidecar --settings <resolved.json> -- <cmd>` directly if the hidden GUI never answers.

## Backend (Rust)

`src-tauri/src` modules:

- `profiles/` — profile store (`~/.config/sandbox-it/profiles/<id>.json`), category & preset definitions (`presets.rs`: 9 categories, 23 presets), custom preset store (`custom_presets.rs`: `~/.config/sandbox-it/presets/<id>.json`, category/global scope), strict schema validation.
- `sessions.rs` — `SessionManager`: launches/stops sandboxed apps, tracks live sessions (protected vs. bypassed), aggregates activity (denials are recorded for review in the Activity tab), bridges headless `--run` sessions into the tray host.
- `conflicts.rs` — single-instance launch guard: scans for outside instances of the profile's executable and stops them on request (start stamps are re-checked before signaling, so a reused PID is never killed); the headless `--run` path checks the same rule without a prompt.
- `backends.rs` — declared-backends wrapper rendering (`runtime/<id>.contain.sh`, `0700`; backend + app share one sandbox, `allowLocalBinding` defaulted on macOS), sentinel setup, and hostile-file failure reading (`O_NOFOLLOW`, bounded read, declared-name filtering).
- `proc_tree.rs` — process-tree helpers (`parentage`, `children_of`, `descendants`, `ps_process_table`, `comm_of`) reused by the single-instance launch guard, the launch-conflict scan, and the tray's owned-process accounting.
- `updates.rs` — update checking (GitHub API poll every 5 min and at startup; transient errors retry with capped backoff while 4xx/rate-limit errors fail immediately, cancelled on demo/settings change via generation guard), signed self-update via `tauri-plugin-updater` for macOS `.app` and Linux AppImage (GitHub API fallback when the plugin finds nothing newer or errors, e.g. before signed artifacts exist), tray badge, in-app banner, and post-update release-notes state.
- `bridge.rs` — daemon socket server (`flock`-guarded bind) so external processes (e.g. launchers) can reach the GUI's session manager, including in-place TTY-preserving restarts (`canRestart` / `restart`).
- `discovery.rs` / `macos_discovery.rs` — installed-app scanning (XDG `.desktop` files on Linux; `/Applications` bundles on macOS, plus launch-constraint inspection via `codesign -d -vvvv`, memoized per bundle path) and command autocomplete.
- `catalog.rs` — indexed lookup into the bundled `catalog.db` SQLite resource.
- `inference.rs` — local inference-server probing: std-only TCP/HTTP probe, parallel port scan, coarse installed-check (powers the ai-agent Inference Servers card).
- `launcher.rs` / `macos_launcher.rs` — install/remove native launchers (`.desktop` entries; wrapper `.app` bundles in `~/Applications`, ad-hoc codesigned on install so Gatekeeper accepts them); profile deletion removes the launcher first and aborts if removal fails.
- `sidecar.rs` — resolves the sidecar and seccomp binary, runs `--check-env`, spawns sessions.
- `settings.rs`, `theme.rs`, `tray.rs`, `tray_icon.rs`, `icons.rs`, `activity.rs`, `paths.rs` — app settings (XDG autostart on Linux, LaunchAgent autostart on macOS with `launchctl bootout` on disable, start-hidden, close-to-tray, per-app tray icons, scale, theme incl. macOS `AppleAccentColor`, background animation), tray menu (global icon, plus one icon per running app when `per_app_tray_icons` is on: app icon + shield badge, per-app menu, focus/close/preset actions; an update badge dot and "Update available" item appear when a newer release exists), tray icon rasterization (shield + status dot drawn into RGBA), icon resolution (freedesktop on Linux; `.icns` extraction with `sips` PNG fallback, `iconutil -c icns` export, and `Assets.car` / `NSWorkspace` fallback on macOS; results cached in memory and on disk (30-day hit TTL; misses expire after 1 day so icon-less apps get re-checked), activity log, data paths (augments Finder/Dock `PATH` on macOS with Homebrew, `/usr/local/bin`, `/opt/local/bin`, `~/.local/bin`, and `~/.cargo/bin`).

Frontend commands are registered in `lib.rs` (`invoke_handler`): profiles CRUD, categories, custom presets (list/save/promote/demote/delete, apply, restart, baseline), discovery, catalog lookup, inference probe/scan/installed, launcher install/remove, session launch/stop/restart, launch-conflict check/stop, activity, blocked-path/domain allow/deny, settings, icons, updates (state/start/dismiss, post-update state, mark notes seen). `tauri-plugin-mcp-bridge` is gated behind the optional Cargo feature `mcp-bridge`.

## Data layout

| Path | Contents |
| --- | --- |
| `~/.config/sandbox-it/` | `settings.json` (incl. `update_checks`, `dismissed_update_version`, `notes_seen_version` for update notifications), `profiles/*.json`, `presets/*.json` (custom presets), `runtime/*.json` (resolved `SandboxRuntimeConfig` per app), `runtime/<profile-id>.contain.sh` (declared-backends wrapper: launches the declared backends and the app in one sandbox; `0700`, embeds each backend's argv) |
| `~/.local/share/sandbox-it/` | `logs/`, `app-data/<profile-id>/` (per-app data inside the sandbox), `icons/` (resolved icon cache, 30-day TTL) |
| `$XDG_RUNTIME_DIR/sandbox-it/daemon.sock` (fallback `~/.cache/…`) | GUI daemon socket |

## Platform adapters

- **Linux** — sandboxing via bubblewrap + seccomp; launchers are `.desktop` files in `~/.local/share/applications` (`Terminal=true` for CLI/TUI apps). Chromium/Electron apps that ignore proxy env vars get a `--proxy-server` hint when network rules exist. WSL2/WSLg supported (`/mnt/wslg`, `/dev/dxg`); the diagnostics page flags `usernsRestricted` hosts (Ubuntu 24.04+ AppArmor).
- **macOS** — sandboxing via the runtime's Seatbelt (`sandbox-exec`) adapter with macOS-specific capabilities (`allowBrowserProcess`, `allowAppleEvents`, `enableWeakerNetworkIsolation`, `allowProcessSignals`, `network.allowMachLookup`). Launchers are wrapper `.app` bundles (`Info.plist` + `iconutil`-exported `.icns`) in `~/Applications`; TUI/CLI wrappers launch via `open -a "${SANDBOX_IT_TERMINAL:-Terminal}" run.command` to avoid Automation TCC prompts. Chromium/Electron `--proxy-server` hints resolve the runtime's ephemeral `HTTP_PROXY` port at exec time via `/bin/sh`. Resolved runtime configs for native GUI `.app` profiles automatically add `allowWrite` entries for their `~/Library/{Application Support,Caches,Preferences}` directories, while CLI/TUI profiles use isolated `XDG_*_HOME` directories. Handles `RunEvent::Reopen` for Dock reopen; macOS TCC permissions (camera, mic, screen recording) and Gatekeeper attach to the wrapper (bundles are ad-hoc codesigned on install; release `.app`s are not notarized).

## Frontend

`src/` — Svelte 5 runes, shadcn-svelte UI. `App.svelte` is a master–detail layout: sidebar with the app list, search (Ctrl+F), and views for the add-app wizard, diagnostics, settings, about. Selected apps show seven tabs: **Overview**, **Files & folders**, **Network**, **Hardware & devices**, **Credentials**, **Activity**, **Launch**. The Overview tab keeps the selected preset highlighted and, when the profile exactly equals another preset (built-in before custom), activates that preset directly — no restart is ever needed, since an exact match changes no config values; otherwise it marks the stored preset modified and lists each change in the "Save as custom preset" card. State lives in `src/lib/*.svelte.ts` stores; typed API wrappers in `src/lib/api/`.

For the full engine-side specification, see `../sandbox-runtime/specs/sandbox-runtime-spec.md`; design specs for this repo live in `docs/superpowers/specs/`.