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
| `pnpm test:e2e` | Browser-mode GUI e2e: headless Chromium + mocked IPC (CI-fast) |
| `pnpm test:e2e:gui` | Tauri-mode GUI e2e: real webview via socket bridge (needs a display; local only) |
| `pnpm website:dev` / `website:build` / `website:check` | Promotional website dev server / production build (`website/dist/`) / type-check |
| `pnpm website:screenshots` / `website:og` | Refresh all 22 Dark & Light app screenshots / regenerate the `1200×630` Open Graph card |
| `cd src-tauri && cargo test` | Rust unit tests + headless sandbox e2e harness (real sidecar + Seatbelt/bwrap; skips when the sidecar is not built; needs `src-tauri/resources/catalog.db` — run `pnpm catalog:build` on a fresh clone) |

`pnpm tauri build` runs `catalog:build && build` first (configured as `beforeBuildCommand`).

## Full verification

```bash
pnpm catalog:validate && pnpm check && pnpm test && pnpm test:catalog \
  && pnpm build && pnpm catalog:build && (cd src-tauri && cargo test && cargo check)
```

## Notes

- Generated catalog TOMLs are committed source (see `.gitignore`); only intermediates (`catalog/cache/`, `candidates.json`, quarantine/classification logs) are ignored.
- The sidecar binary and vendored seccomp helper are gitignored; rebuild them with `pnpm build:sidecar` after changing the runtime checkout.
- Profile/settings shapes live in `src-tauri/src/profiles/` (Rust, source of truth for validation) and `src/lib/types/` (TypeScript mirrors); the app-settings mirror lives in `src/lib/settings.ts`.
- CI runs in `.github/workflows/test.yml` across Ubuntu and `macos-15-intel`.
- For local MCP debugging, enable the optional `mcp-bridge` Cargo feature (`--features mcp-bridge`).