# Usage

## First run

Sandbox-It opens with the app list. Add your first application with **Add** (top-left) — the wizard recognizes most known apps from the built-in catalog and only asks what it cannot infer.

## Adding an app

The wizard adapts to what it knows:

- **Catalog hit** → 2 steps: *Application* → *Protection*, with a "Recognized as … · Change category" banner.
- **Catalog miss** (custom scripts, internal tools) → 3 steps: *Application* → *Category* → *Protection*, using a confidence heuristic for the category.

Pick the target command (autocomplete searches installed apps and your `PATH`), a working directory, and a **protection level** preset (`strict` / `balanced` / `open`). Every preset can be fine-tuned afterwards on the app's permission tabs.

## Per-app tabs

- **Overview** — what the sandbox currently grants (folders, network, hardware) and the protection-level presets with "Customize details…".
- **Files & folders** — allow/deny paths for reading and writing; every list accepts typed entries.
- **Network** — allowed/denied domains and wildcards, `host:port`, IPv4/IPv6 rules, and port lists; open internet is an explicit opt-in, never a wildcard.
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