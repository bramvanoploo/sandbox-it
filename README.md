# Sandbox-It

> **Early development — experimental.** Sandbox-It is pre-1.0: expect rough edges, breaking changes, and gaps. Sandbox enforcement is best-effort today, not a hardened security boundary — use with care.

Least-privilege sandboxing for every app you run — GUI, TUI, or CLI — on Linux and macOS. You choose the folders, hardware, and websites each app may use; everything else is blocked, while the app itself behaves exactly as it normally would.

![Sandbox-It main window](docs/assets/main-window.png)

## Why

Modern tools — especially AI coding agents and harnesses — ask for far more access than they need: your SSH keys, cloud credentials, the whole filesystem, the whole internet. A harness that reads a malicious README, follows a prompt-injected instruction, or pulls a poisoned dependency inherits *all* of that access.

Sandbox-It gives each app a minimal, explicit policy — the files it may write, the domains and ports it may reach, the hardware it may use — enforced by the [`@bramvanoploo/sandbox-runtime`](../sandbox-runtime) engine (bubblewrap + seccomp on Linux, sandbox-exec on macOS). If the policy says no, the kernel says no: the app cannot work around it.

**Who this is for:**

- **Security-focused users** who want browser, chat, and agent apps contained without VMs or dedicated machines.
- **Organizations** that need to protect source code and data from AI tools, contractors, and untrusted desktop software — per-app policies you can audit and reproduce.
- **AI enthusiasts** who want to keep using agents and harnesses without handing them `~/.ssh` and the open internet.

## What it protects against

- Credential theft (`~/.ssh`, `~/.aws`, token files — denied or masked per app)
- Data exfiltration (network allowlists per domain/port; "open internet" is opt-in, never a wildcard)
- Prompt-injected file writes (per-app write allowlists; everything else read-only or denied)
- Hardware snooping (camera, mic, display, GPU, clipboard, PTY are explicit capabilities)

**What it does not:** protect a compromised kernel, replace secret management, or sandbox the GUI itself. Policies are per-app, not per-process-tree escapes — anything granted can be used by that app.

## Features

- **Per-app sandbox profiles** — filesystem paths, hardware capabilities (display, GPU, audio, camera, clipboard, PTY), network rules (domains, wildcards, IPv4/IPv6, `host:port`), and credential hiding (deny or mask files/env vars, opt-in plaintext injection).
- **9 app categories with ready-made presets** (AI agent, web browser, audio/video production, chat, CLI tools, services…) so protection is one click; tune every detail afterwards.
- **Custom presets** — save any tuned configuration as a reusable preset, scoped to a category or global, and apply, promote, demote, or delete it from the wizard or Overview tab.
- **App catalog with recognition** — ~21,500 known Linux/macOS apps map straight to a category and preset; unknown commands fall back to a heuristic wizard.
- **Native launchers** — install a `.desktop` entry (Linux/WSL2) or wrapper `.app` (macOS) that runs the app sandboxed, straight from your app menu.
- **Live sessions** — launch from the GUI, watch blocked activity in real time, allow or deny individual domains/paths on the fly, and answer permission prompts from sandboxed apps.
- **Inference-server selection** — for ai-agent profiles, probe known local/remote servers (Ollama, LM Studio, llama.cpp, vLLM, Strata, …), allow only the chosen endpoints, and hint when a server is installed but not running.
- **Backend escape detection & containment (Linux)** — a sandboxed app talking to a host loopback service outside its sandbox is surfaced with a warning, and one click stops the external backend and relaunches the session with it contained inside the sandbox.
- **Single-instance launch** — launching an app that already runs outside the sandbox prompts you to stop the running copy and start the sandboxed one; the headless launcher enforces the same rule.
- **System tray, autostart & diagnostics** — sessions at a glance, optional login start, plus an environment check that reports missing sandbox dependencies and WSL/unsandboxed-kernel issues.

![Add-app wizard, inference step](docs/assets/wizard-inference.png)

## Platforms

- **Linux** — all window managers and desktop environments (GNOME, KDE, Sway, Hyprland, i3, XFCE; X11, Wayland), including **WSL2/WSLg**.
- **macOS** — native `.app` launchers and login-item autostart.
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
| [docs/aur.md](docs/aur.md) | AUR package: submission, checksums, per-release updates |
| [docs/superpowers/specs/](docs/superpowers/specs/) | Design specs for every feature, for future reviewers |

## License

GPL-2.0 — see [LICENSE](LICENSE).