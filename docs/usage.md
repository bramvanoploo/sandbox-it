# Usage

## First run

Sandbox-It opens with the app list. Add your first application with **Add** (top-left) — the wizard recognizes most known apps from the built-in catalog and only asks what it cannot infer.

## Adding an app

The wizard adapts to what it knows:

- **Catalog hit** → *Application* → *Protection*, with a "Recognized as … · Change category" banner.
- **Catalog miss** (custom scripts, internal tools) → *Application* → *Category* → *Protection*, using a confidence heuristic for the category.
- **ai-agent apps** → a trailing *Inference* step; vendor-locked agents (Cursor, Copilot, Gemini, Antigravity, Kiro) skip it entirely.

Pick the target command (autocomplete searches installed apps and your `PATH`), a working directory, and a preset for the category — each preset shows its protection level (`strict` / `balanced` / `open`). Every preset can be fine-tuned afterwards on the app's permission tabs, and the result saved as a **custom preset** (scoped to the profile's category or global) for reuse.

## Inference servers

ai-agent profiles end with an **Inference** step in the wizard (and the Inference Servers card on the Network tab). Pick from known servers — Ollama, LM Studio, llama.cpp, vLLM, SGLang, Jan, GPT4All, Strata, … — or a custom host/port. Each selection is probed (✓/✗); when nothing answers, Sandbox-It scans the usual loopback ports and hints when a server is installed but not running. The step is skippable. Selected endpoints get allow rules for `localhost`, `127.0.0.1`, and `[::1]` on their port; nothing else reaches the model server. On WSL2, a server running on the Windows host needs that machine's IP unless networking is mirrored.

## Per-app tabs

- **Overview** — what the sandbox currently grants (folders, network, hardware), the protection-level presets with "Customize details…", and a **Custom presets** card to save the current configuration and apply, promote, demote, or delete saved ones.
- **Files & folders** — allow/deny paths for reading and writing; every list accepts typed entries.
- **Network** — allowed/denied domains and wildcards, `host:port`, IPv4/IPv6 rules, and port lists; open internet is an explicit opt-in, never a wildcard. ai-agent profiles also get the Inference Servers card here.
- **Hardware & devices** — capabilities (display, GPU, audio, camera, clipboard, PTY).
- **Credentials** — hide files and env vars (deny or mask); unknown credential keys the GUI doesn't model are preserved on save.
- **Prompts** — let the sandboxed app ask for permission at runtime instead of pre-approving everything: network and filesystem prompts, per-item mute, and "always allow" lists.
- **Activity** — live log of blocked and allowed events; one-click **allow/deny** for blocked domains, which hot-swaps into the running session without restarting it.
- **Launch** — working directory, extra command parameters/args, and native launcher install/remove.

Each profile carries an **expert mode** switch (default off) that reveals advanced controls — git-config access, device nodes, local binding, unauthenticated proxy, Unix sockets. It is UI-only: toggling it never marks the profile customized and never reaches the runtime config.

## Launching

- **From the GUI** — the Launch button starts the app as a monitored session; live status (Protected / Unprotected · PID) shows in the header and sidebar.
- **From your app menu** — install a native launcher (`.desktop` on Linux/WSL2, wrapper `.app` on macOS) to run the app sandboxed without opening Sandbox-It. The launcher calls the headless sidecar directly.
- **Test/learn mode** — GUI-launched sessions stream events live so you can watch what the app *would* have done and tighten the profile.

## Tray & windows

The system tray lists active sessions and navigates to them. Settings control start-on-login (XDG autostart on Linux, LaunchAgent on macOS — effective at next login), start-hidden, close-to-tray, UI scale, and theme (system full/accent, light, dark).

## Diagnostics

**System & Diagnostics** runs the sidecar's `--check-env` and reports missing sandbox dependencies (`bwrap`, `socat`), restricted user namespaces (Ubuntu 24.04+ AppArmor), audio-socket caveats (PipeWire/PulseAudio share one socket: playback and capture cannot be separated), and WSL detection — with remediation hints.