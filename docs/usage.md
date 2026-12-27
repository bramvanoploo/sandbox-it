# Usage

## First run

Sandbox-It opens with the app list. Add your first application with **Add** (top-left) — the wizard recognizes most known apps from the built-in catalog and only asks what it cannot infer.

## Adding an app

The wizard adapts to what it knows:

- **Catalog hit** → *Application* → *Protection*, with a "Recognized as … · Change category" banner.
- **Catalog miss** (custom scripts, internal tools) → *Application* → *Category* → *Protection*, using a confidence heuristic for the category.
- **ai-agent apps** → a trailing *Inference* step; vendor-locked agents (Cursor, Copilot, Gemini, Antigravity, Kiro) skip it entirely.

Pick the target command (autocomplete searches installed apps and your `PATH`), a working directory, and a preset for the category — each preset shows its protection level (`strict` / `balanced` / `open`). Every preset can be fine-tuned afterwards on the app's permission tabs, and the result saved as a **custom preset** (scoped to the profile's category or global) for reuse. On macOS, the installed-app list is split: sandboxable apps on top, and a disabled *Can't be sandboxed* group at the bottom for apps Apple won't launch under a sandbox (system apps); hover a row for the reason.

## Inference servers

ai-agent profiles end with an **Inference** step in the wizard (and the Inference Servers card on the Network tab). Pick from known servers — Ollama, LM Studio, llama.cpp, vLLM, SGLang, Jan, GPT4All, Strata, … — or a custom host/port. Each selection is probed (✓/✗); when nothing answers, Sandbox-It scans the usual loopback ports and hints when a server is installed but not running. The step is skippable. Selected endpoints get allow rules for `localhost`, `127.0.0.1`, and `[::1]` on their port; nothing else reaches the model server. On WSL2, a server running on the Windows host needs that machine's IP unless networking is mirrored.

## Per-app tabs

- **Overview** — what the sandbox currently grants (folders, network, hardware), the protection-level presets with "Customize details…", and a **Custom presets** card to save the current configuration and apply, promote, demote, or delete saved ones.
- **Files & folders** — allow/deny paths for reading and writing; every list accepts typed entries.
- **Network** — allowed/denied domains and wildcards, `host:port`, IPv4/IPv6 rules, and port lists; open internet is an explicit opt-in, never a wildcard. ai-agent profiles also get the Inference Servers card here. On macOS, expert mode also exposes `allowMachLookup`.
- **Hardware & devices** — capabilities (display, GPU, audio, camera, clipboard, PTY), plus macOS Seatbelt options (browser subprocesses, Apple Events, process signals, weaker network isolation).
- **Credentials** — hide files and env vars (deny or mask); unknown credential keys the GUI doesn't model are preserved on save. On macOS, file masking degrades to deny.
- **Activity** — live log of blocked and allowed events; identical events collapse into one row with a count (expand it to see the individual events), and a keyword filter narrows the list. One-click **allow/deny** for blocked domains (hot-swaps into the running session), **allow read/write** for blocked paths (filesystem rules are fixed at exec, so a grant while the app runs offers **Restart** to pick it up). Declared backends that fail to start appear as **Backend** rows (filter chip on by default) — fix the command in the Launch tab's Backends card. This is the runtime review surface: denials fail closed until you act, though rules remain editable in the Files & folders and Network tabs.
- **Launch** — working directory, extra command parameters/args, declared backends, and native launcher install/remove.

Each profile carries an **expert mode** switch (default off) that reveals advanced controls — git-config access, device nodes, local binding, unauthenticated proxy, Unix sockets. It is UI-only: toggling it never marks the profile customized and never reaches the runtime config.

## Launching

- **From the GUI** — the Launch button starts the app as a monitored session; live status (Protected / Unprotected · PID) shows in the header and sidebar.
- **From your app menu** — install a native launcher (`.desktop` on Linux/WSL2, wrapper `.app` on macOS) to run the app sandboxed without opening the main window. The launcher runs `sandbox-it --run`, which bridges into the tray host (starting it hidden via `--hidden` if no GUI is running) and falls back to the headless sidecar directly if unavailable. On macOS, TUI/CLI wrappers open in Terminal by default; set `SANDBOX_IT_TERMINAL` to use another terminal app.
- **Single-instance launch** — if the app is already running outside the sandbox, Sandbox-It prompts you to stop the running copy and start the sandboxed session; the headless launcher enforces the same rule.
- **Declared backends** — a profile can declare backends (Launch → Backends card) that launch **inside** the app's sandbox at launch time, sharing one sandbox with the app. There is no mid-run warning or containment prompt.
- **Test/learn mode** — GUI-launched sessions stream events live so you can watch what the app *would* have done and tighten the profile.

## Tray & windows

The system tray lists active sessions and navigates to them. Quit is unavailable while a session runs, so the tray cannot be closed out from under a running app. Launching from a native launcher with no GUI open starts the tray host hidden; it exits once its last session ends. Settings control start-on-login (XDG autostart on Linux, LaunchAgent on macOS — effective at next login), start-hidden, close-to-tray, per-app tray icons, UI scale, theme (system full/accent, light, dark, Sudo Systems dark/light), background animation, and update checks.

## Updates

Sandbox-It checks GitHub for a newer release at startup and every 5 minutes (Settings toggle, on by default). When one exists, a banner in the app and a dot on the tray icon (plus a version menu item) offer the update; a confirmation dialog precedes the restart. macOS `.app` and Linux AppImage installs self-update from signed artifacts; deb/rpm installs get a dismissible notice that opens the release page. After an update, the new release notes are shown once.

## Diagnostics

**System & Diagnostics** runs the sidecar's `--check-env` and reports environment details and remediation hints across both Linux (`bwrap`, `socat`, restricted user namespaces on Ubuntu 24.04+ AppArmor, shared PipeWire/PulseAudio socket caveats, WSL detection) and macOS (Seatbelt environment and capability warnings).