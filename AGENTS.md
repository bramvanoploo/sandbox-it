# Sandbox-It (Tauri v2 GUI & Launcher)

Before making architectural decisions or scaffolding code, read:
- `docs/HANDOFF.md` — architecture, sidecar protocol, profile schema, and Linux/WSL2-first / macOS-second plan.
- `../sandbox-runtime/specs/sandbox-runtime-spec.md` — complete spec of the underlying `@bramvanoploo/sandbox-runtime` engine.

Core constraints:
- **Tauri v2** desktop app + compiled headless `srt` sidecar (`--settings`, `--check-env`, `--events-fd`, `--control-fd`).
- Support **Linux** (all WMs/DEs) and **WSL2/WSLg** first, then **macOS** (no Windows).
- Map app sandbox policies directly to `SandboxRuntimeConfig` (including `capabilities`, `filesystem.allowDevices`, and `host:port`/IPv4/IPv6 rules) rather than re-implementing OS sandboxing in this repo.
- Where choices are needed, optimize for the widest compatibility and long-term maintainability.
