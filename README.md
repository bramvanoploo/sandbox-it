# Sandbox-It

![Sandbox-It — least-privilege sandboxing for every app you run](docs/assets/readme-hero.png)

[![Sandbox-It Overview tab: per-app protection level, files, network and hardware grants](website/public/screenshots/dark/hero-overview.png)](https://sandbox-it.sudo.systems)

> [!WARNING]
> **Early development — experimental.** Sandbox-It is pre-1.0: expect rough edges, breaking changes, and gaps. Sandbox enforcement is best-effort today, not a hardened security boundary — use with care.

Least-privilege sandboxing for every app you run — GUI, TUI, or CLI — on Linux and macOS. You choose the folders, hardware, and websites each app may use; everything else is blocked, while the app itself behaves as it normally would.

Website: [sandbox-it.sudo.systems](https://sandbox-it.sudo.systems)

## Install

**macOS — Homebrew** ([tap](https://github.com/bramvanoploo/homebrew-sandbox-it)):

```bash
brew tap bramvanoploo/homebrew-sandbox-it
brew install --cask sandbox-it
```

Homebrew 6 trusts non-official taps only explicitly; if the short-name install
above is refused, trust this cask once first:

```bash
brew trust --cask bramvanoploo/sandbox-it/sandbox-it
```

Releases are not notarized, but Homebrew does not set the quarantine bit, so no
extra step is needed. For a manual `.dmg`, see the macOS note under Supported
Platforms.

## Why Sandbox-It

Modern tools — especially AI coding agents and harnesses — ask for far more access than they need: your SSH keys, cloud credentials, the entire filesystem, and the open internet. An agent that reads a malicious README, follows a prompt-injected instruction, or pulls a poisoned dependency inherits *all* of that access.

Sandbox-It gives each app a minimal, explicit policy — the files it may write, the domains and ports it may reach, and the hardware it may use — enforced by the [`@bramvanoploo/sandbox-runtime`](https://github.com/bramvanoploo/sandbox-runtime) engine (bubblewrap + seccomp on Linux, Seatbelt/`sandbox-exec` on macOS). If the policy says no, the kernel says no: the app cannot work around it.

**Who this is for:**

- **Security-focused users** who want browsers, chat clients, and agents contained without VMs or dedicated machines.
- **Organizations** that need auditable, reproducible per-app policies to protect source code and data from AI tools, contractors, and untrusted desktop software.
- **AI enthusiasts** who want to use agents and harnesses without handing them `~/.ssh` and unrestricted network access.

## Security Model

**What it protects against:**

- **Credential theft** — `~/.ssh`, `~/.aws`, and token files are denied or masked per app (on macOS, file masking degrades to deny).
- **Data exfiltration** — network allowlists per domain and port; "open internet" is explicit opt-in, never a `*` wildcard.
- **Prompt-injected file writes** — per-app write allowlists; everything else is read-only or denied.
- **Hardware snooping** — camera, microphone, display, GPU, clipboard, and PTY access are explicit capabilities.

**Out of scope / limitations:**

- Does not protect against a compromised kernel, replace a secret manager, or sandbox the Sandbox-It GUI itself.
- Policies are per-app rather than per-process-tree — anything granted to an app can be used by that app.

## Key Features

### Profiles & Policy

- **Per-app sandbox profiles** — filesystem paths, hardware capabilities (display, GPU, audio, camera, clipboard, PTY, plus macOS Seatbelt options), network rules (domains, wildcards, IPv4/IPv6, `host:port`, ports), and credential hiding.
- **9 app categories & 23 built-in presets** — AI agent, web browser, audio/video production, chat, CLI tools, services, and more; start from one click and fine-tune every detail afterwards.
- **Custom presets** — save any tuned configuration as a reusable category-scoped or global preset, and apply, promote, demote, or delete it from the wizard or Overview tab.
- **Preset modification indication** — the Overview tab marks a tuned preset as modified and lists exactly what changed, and auto-activates a built-in or custom preset once the configuration matches it exactly.
- **App catalog with recognition** — ~21,500 known Linux and macOS apps map straight to a category and preset; unknown commands fall back to a heuristic wizard.
- **Crash prevention** — toggles that would break the app are locked or warned (capabilities its app type requires), the app's own data/config dirs stay writable and protected from deny rules (a blocked write to the app's own folder is allowed automatically and the user is told), and an already-broken profile is flagged on Overview.

### AI Agent Protection

- **Inference-server selection** — for `ai-agent` profiles, probe known local/remote servers (Ollama, LM Studio, llama.cpp, vLLM, Strata, …), allow only the chosen endpoints, and hint when a server is installed but not running.

### Runtime & Desktop Integration

- **Declared backends** — a profile can declare backend services (Launch → Backends card) that launch **inside** the app's sandbox alongside the app, sharing one sandbox; no mid-run warning or containment prompt.
- **Live sessions** — launch from the GUI, watch blocked activity in real time, and allow or deny individual accesses from the Activity tab; the tray keeps that surface reachable while apps run.
- **Native launchers** — install a `.desktop` entry (Linux/WSL2) or wrapper `.app` bundle (macOS) that runs the app sandboxed directly from your app menu.
- **Single-instance launch guard** — launching an app that is already running outside the sandbox prompts you to stop the running copy and start the sandboxed one; the headless launcher enforces the same rule.
- **System tray, autostart & diagnostics** — active sessions at a glance (optional per-app icons), optional login start, and an environment check reporting missing sandbox dependencies and platform caveats.
- **Update notifications** — periodic GitHub release checks with an in-app banner and tray indicator; signed self-update on macOS `.app` and Linux AppImage, dismissible notices elsewhere, release notes shown once after updating.

## Supported Platforms

| Platform | Sandbox engine | Native launchers | Autostart | Notes |
| --- | --- | --- | --- | --- |
| **Linux** (X11 / Wayland, all WMs & DEs) | `bubblewrap` + `seccomp` | `.desktop` in `~/.local/share/applications` | XDG autostart | Requires `bwrap` and `socat` |
| **WSL2 / WSLg** | `bubblewrap` + `seccomp` | `.desktop` | XDG autostart | Supports `/mnt/wslg` and `/dev/dxg`; host inference servers need Windows host IP unless mirrored |
| **macOS** (Apple Silicon & Intel) | Seatbelt (`sandbox-exec`) | Wrapper `.app` in `~/Applications` | LaunchAgent | Universal binary; TCC & Gatekeeper apply to wrapper apps |

No Windows support.

### macOS install note

Release `.dmg` builds are not notarized (no Apple Developer ID). After moving the app to `/Applications`, clear the quarantine bit once:

```bash
xattr -dr com.apple.quarantine /Applications/Sandbox-It.app
```

The Homebrew cask lives in the [`bramvanoploo/homebrew-sandbox-it`](https://github.com/bramvanoploo/homebrew-sandbox-it) tap and is updated automatically per release; [`packaging/homebrew/sandbox-it.rb`](packaging/homebrew/sandbox-it.rb) is the template it is seeded from. The [MacPorts Portfile](packaging/macports/Portfile) is not submitted to a ports tree yet. MacPorts installs clear the quarantine bit on install; Homebrew installs do not set it, so the cask needs no extra step.

## Quick Start

### Prerequisites

- **pnpm** (frontend), **Bun** (sidecar & catalog scripts), and a **Rust toolchain** (Tauri backend)
- A sibling checkout of [`sandbox-runtime`](https://github.com/bramvanoploo/sandbox-runtime) at `../sandbox-runtime` (override with `SANDBOX_RUNTIME_DIR`)
- **Linux runtime dependencies:** `bwrap` and `socat` (reported in-app under **System & Diagnostics** if missing)

### Build & Run

```bash
pnpm install
pnpm build:sidecar      # compiles srt-sidecar from ../sandbox-runtime (needs bun)
pnpm catalog:build      # compiles catalog/apps/*.toml into src-tauri/resources/catalog.db
pnpm tauri dev          # run the app
```

## Documentation

| Guide | Contents |
| --- | --- |
| [docs/architecture.md](docs/architecture.md) | Tech stack, sidecar protocol, process model, platform adapters, data layout |
| [docs/usage.md](docs/usage.md) | Using the app: wizard, presets, tabs, launching, declared backends, tray, diagnostics |
| [docs/profiles.md](docs/profiles.md) | Profile schema, categories, presets, custom presets, `SandboxRuntimeConfig` mapping |
| [docs/catalog.md](docs/catalog.md) | Catalog format, matching precedence, curated vs. generated entries, build pipeline |
| [docs/development.md](docs/development.md) | Dev setup, scripts, tests, CI, verification commands |
| [docs/macos-only-work.md](docs/macos-only-work.md) | macOS hardware verification status and remaining interactive checks |
| [docs/aur.md](docs/aur.md) | AUR package: submission, checksums, per-release updates |
| [docs/superpowers/specs/](docs/superpowers/specs/) | Design specs for features and architecture decisions |

## License

GPL-2.0 — see [LICENSE](LICENSE).
