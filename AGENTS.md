# Sandbox-It (Tauri v2 GUI & Launcher)

Before making architectural decisions or scaffolding code, read:
- `docs/architecture.md` — architecture, sidecar protocol, platform adapters; profile schema lives in `docs/profiles.md`.
- `../sandbox-runtime/specs/sandbox-runtime-spec.md` — complete spec of the underlying `@bramvanoploo/sandbox-runtime` engine.

Core constraints:
- **Tauri v2** desktop app + compiled headless `srt` sidecar (`--settings`, `--check-env`, `--events-fd`, `--control-fd`).
- Support **Linux** (all WMs/DEs) and **WSL2/WSLg** first, then **macOS** (no Windows).
- Map app sandbox policies directly to `SandboxRuntimeConfig` (including `capabilities`, `filesystem.allowDevices`, and `host:port`/IPv4/IPv6 rules) rather than re-implementing OS sandboxing in this repo.
- Where choices are needed, optimize for the widest compatibility and long-term maintainability.

## Before reporting work done (mandatory)

Not on every edit. Run this gate at one checkpoint: immediately before telling the user a bug is fixed or a feature is implemented.

1. **Update test coverage to match the change** — unit *and* e2e. Add cases for the new behavior and its branches; keeping the existing suite green is not enough.
   - Unit: `pnpm test` (frontend), `pnpm test:catalog` (catalog scripts), `cargo test` in `src-tauri` (Rust + headless sandbox harness).
   - E2E: `pnpm test:e2e` (browser mode, always runnable); `pnpm test:e2e:gui` when a display is available.
   - Also run `pnpm check` and, for catalog/schema changes, `pnpm catalog:validate`.
2. **Review with the `ponytail-review` skill** on the resulting diff, and fix every finding automatically.
3. **Only stop and ask** when a finding needs a real choice (scope, behavior, trade-off, version, release). Present those choices; apply the unambiguous fixes regardless.
