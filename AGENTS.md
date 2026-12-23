# Sandbox-It (Tauri v2 GUI & Launcher)

Before making architectural decisions or scaffolding code, read:
- `docs/architecture.md` — architecture, sidecar protocol, platform adapters; profile schema lives in `docs/profiles.md`.
- `../sandbox-runtime/specs/sandbox-runtime-spec.md` — complete spec of the underlying `@bramvanoploo/sandbox-runtime` engine.

Core constraints:
- **Tauri v2** desktop app + compiled headless `srt` sidecar (`--settings`, `--check-env`, `--events-fd`, `--control-fd`).
- Support **Linux** (all WMs/DEs) and **WSL2/WSLg** first, then **macOS** (no Windows).
- Map app sandbox policies directly to `SandboxRuntimeConfig` (including `capabilities`, `filesystem.allowDevices`, and `host:port`/IPv4/IPv6 rules) rather than re-implementing OS sandboxing in this repo.
- Where choices are needed, optimize for the widest compatibility and long-term maintainability.

Machine-local secrets (never commit): local updater builds (`createUpdaterArtifacts: true`) need the minisign private key via `TAURI_SIGNING_PRIVATE_KEY` (generated at `~/.tauri/sandbox-it-updater.key` on one machine; CI signs with the repo secret of the same name). A second dev machine needs a copy of the same keypair — or a fresh keypair plus the new pubkey in `tauri.conf.json`.
