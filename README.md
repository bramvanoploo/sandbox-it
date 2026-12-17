# Sandbox-It

Sandbox-It is a desktop app for Linux and macOS that runs any installed application — GUI, TUI, or CLI — inside a sandbox. You pick the folders, hardware, and websites an app may use; everything else is blocked, while the app itself behaves exactly as it normally would.

![Sandbox-It main window](docs/assets/screenshot.png)

## Why

AI agents, coding harnesses, browsers, and desktop tools routinely need far more access than they should have: your SSH keys, cloud credentials, the whole filesystem, the whole internet. Sandbox-It gives each app a minimal, explicit policy — the files it may write, the domains and ports it may reach, the hardware it may use — enforced by the `@bramvanoploo/sandbox-runtime` engine (bubblewrap + seccomp on Linux, sandbox-exec on macOS).

## Features

- **Per-app sandbox profiles** for filesystem paths, hardware capabilities (display, GPU, audio, camera, clipboard, PTY), and network rules (domains, wildcards, IPv4/IPv6, `host:port`).
- **9 app categories with ready-made presets** (AI agent, web browser, audio/video production, chat, CLI tools, services…) so protection is one click; tune every detail afterwards.
- **App catalog with recognition** — ~21,500 known Linux/macOS apps map straight to a category and preset; unknown commands fall back to a heuristic wizard.
- **Native launchers** — install a `.desktop` entry (Linux/WSL2) or wrapper `.app` (macOS) that runs the app sandboxed, straight from your app menu.
- **Live sessions** — launch from the GUI, watch blocked activity in real time, allow or deny individual domains/paths on the fly, and answer permission prompts from sandboxed apps.
- **System tray & diagnostics** — sessions at a glance, plus an environment check that reports missing sandbox dependencies and WSL/unsandboxed-kernel issues.

## Platforms

- **Linux** — all window managers and desktop environments (GNOME, KDE, Sway, Hyprland, i3, XFCE; X11, Wayland), including **WSL2/WSLg**.
- **macOS** — native `.app` launchers.
- No Windows support.

## Quick start

```bash
pnpm install
pnpm build:sidecar      # compiles srt-sidecar from a sibling ../sandbox-runtime checkout (needs bun)
pnpm catalog:build      # compiles catalog/apps/*.toml into src-tauri/resources/catalog.db
pnpm tauri dev          # run the app
```

Runtime requirements on Linux: `bwrap` and `socat` (the in-app **System & Diagnostics** page reports anything missing, with remediation hints).

## Documentation

| Guide | Contents |
| --- | --- |
| [docs/architecture.md](docs/architecture.md) | Tech stack, sidecar protocol, process model, platform adapters, data layout |
| [docs/usage.md](docs/usage.md) | Using the app: wizard, presets, permissions, prompts, activity, launchers, tray, settings |
| [docs/profiles.md](docs/profiles.md) | Profile schema, categories, presets, and how profiles map to `SandboxRuntimeConfig` |
| [docs/catalog.md](docs/catalog.md) | Catalog format, matching, curated vs. generated entries, build pipeline |
| [docs/development.md](docs/development.md) | Dev setup, scripts, tests, verification commands |

Deeper design history lives in [docs/HANDOFF.md](docs/HANDOFF.md) and [docs/CATALOG_HANDOFF.md](docs/CATALOG_HANDOFF.md).

## License

GPL-2.0 — see [LICENSE](LICENSE).