# Development

## Prerequisites

- **pnpm** (frontend), **bun** (sidecar + catalog scripts), **Rust toolchain** (Tauri backend)
- A sibling checkout of the sandbox engine: `../sandbox-runtime` (override with `SANDBOX_RUNTIME_DIR`)
- On Linux: `bwrap` and `socat` for running sandboxed apps; `xdotool` (with `wmctrl` as fallback) for the per-app tray "Focus window" on X11/WSLg

## Commands

| Command | What it does |
| --- | --- |
| `pnpm dev` / `pnpm tauri dev` | Vite dev server / full Tauri app with hot reload |
| `pnpm build` | Frontend production build (`dist/`) |
| `pnpm build:sidecar` | Compile `srt-sidecar` (embedding `../sandbox-runtime/package.json` version); on Linux copies `apply-seccomp`, on macOS builds an ad-hoc signed universal binary |
| `pnpm catalog:build` / `pnpm catalog:validate` | Compile `catalog/apps/*.toml` → `catalog.db` / validate only |
| `pnpm check` | `svelte-check` type checking |
| `pnpm test` | Vitest (frontend, `src/lib/*.test.ts`) |
| `pnpm test:catalog` | Bun tests for catalog scripts (`scripts/`) |
| `cd src-tauri && cargo test` | Rust unit tests (paths, settings, presets, catalog, sessions/pipe protocol, bridge, window logic) |

`pnpm tauri build` runs `catalog:build && build` first (configured as `beforeBuildCommand`).

## Full verification

```bash
pnpm catalog:validate && pnpm check && pnpm test && pnpm test:catalog \
  && pnpm build && (cd src-tauri && cargo test && cargo check)
```

## Notes

- Generated catalog TOMLs are committed source (see `.gitignore`); only intermediates (`catalog/cache/`, `candidates.json`, quarantine/classification logs) are ignored.
- The sidecar binary and vendored seccomp helper are gitignored; rebuild them with `pnpm build:sidecar` after changing the runtime checkout.
- Profile/settings shapes live in `src-tauri/src/profiles/` (Rust, source of truth for validation) and `src/lib/types/` (TypeScript mirrors).
- CI runs in `.github/workflows/test.yml` across Ubuntu and `macos-15-intel`.
- For local MCP debugging, enable the optional `mcp-bridge` Cargo feature (`--features mcp-bridge`).