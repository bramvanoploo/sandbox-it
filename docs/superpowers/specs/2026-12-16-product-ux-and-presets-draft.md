# Sandbox-It Product UX, Categories, Presets & System Tray Specification (v3 — Reviewed & Optimized)

> **Status:** Reviewed & optimized Phase 1 baseline — ready for milestone planning and revision as needed.
> **Sandboxing Engine:** [`@bramvanoploo/sandbox-runtime`](https://www.npmjs.com/package/@bramvanoploo/sandbox-runtime) (bundled as headless `srt-sidecar`; 1:1 mapping to `SandboxRuntimeConfig`).

---

## 1. Core UX Principle: Zero-Jargon Guided Setup

Sandbox-It is designed for non-technical users: minimal decisions, plain-English descriptions, and sensible defaults that produce a working sandboxed application immediately, without exposing OS-level terms (`bwrap`, `seccomp`, namespaces, Unix sockets).

### Step 1: Choose Application Mode & Target
The user starts by choosing between two clear entry modes:

1. **Desktop Application (`appType: "gui"`)**
   - Live-filtered list of installed desktop applications (discovered from XDG `.desktop` directories on Linux and `/Applications` + `~/Applications` on macOS), displaying icon and name.
   - **"Browse for executable..."** button opening the native OS file picker for standalone binaries, AppImages, or custom scripts.
2. **Terminal / Command-Line Application (`appType: "tui" | "cli"`)**
   - Native OS file picker button to select a binary or script.
   - Manual command/path input with **terminal-style Tab autocomplete** (`Tab` accepts the top completion across `$PATH` executables and filesystem paths).

#### Parameters Builder (Both Modes)
- Users can add an unlimited list of **Flag / Value** rows:
  - **Flag / Key** (required, e.g., `--port`, `-v`, `--profile`)
  - **Value** (optional — omitted for standalone boolean flags like `--verbose`, filled for pairs like `--port` + `8080`)
- Serializes deterministically into `target.args: string[]` (preserving structured rows in profile metadata so editing later remains lossless).

---

## 2. The 7 Application Categories & Tailored Presets

After selecting the target app, the user picks **1 of 7 plain-English categories**, followed by **2–3 tailored protection presets** specific to that category.

### Universal Baseline Guardrails (Applied Across Presets Unless Overridden)
- **Sensitive credentials read-denied (`filesystem.denyRead`):** `~/.ssh`, `~/.aws`, `~/.gnupg`, `~/.config/gcloud`, `~/.kube`
- **Dot-env & Git hooks protected:** `.env` in `filesystem.denyWrite`; `@bramvanoploo/sandbox-runtime` built-in `.git/hooks` & `.git/config` write protection active.
- **Engine Note — "Open Web / Unrestricted Internet" Presets:** `@bramvanoploo/sandbox-runtime`'s `NetworkConfigSchema` intentionally rejects bare `*` / `*:port` in `allowedDomains`, and `allowedDomains: []` blocks all outbound network. Presets marked **"Open Internet"** (Web Browser, Connected Studio, Streaming & Cloud, Connected App, Connected CLI) require an upstream `network.disabled: true` option in `@bramvanoploo/sandbox-runtime` (mirroring `filesystem.disabled: true` — keeping full filesystem, credential, and hardware/device sandboxing active while permitting direct TCP/UDP/WebRTC traffic for browsers, calls, and streaming). Until that flag lands in `sandbox-runtime`, those presets cannot be expressed via `allowedDomains: ["*"]`.

### Category & Preset Matrix

#### 1. AI Agent / Coding Assistant *(e.g., Claude Code, OpenCode, Codex, Aider)*
- **Capabilities:** `pty: true` (all GUI/audio/video/GPU capabilities `false`).
- **Folder prompt:** Asks user to pick their **Project / Workspace folder**.
- **Presets:**
  1. **Project Only (Recommended):** Read/write selected project folder + `/tmp`; credentials protected/masked; network limited to major AI provider APIs (`api.anthropic.com:443`, `api.openai.com:443`, `generativelanguage.googleapis.com:443`).
  2. **Local / Offline AI:** Read/write selected project folder + `/tmp`; network restricted to local model servers (`localhost:11434`, `127.0.0.1:1234`, `localhost:8080`).
  3. **Full Dev Environment:** Read/write selected project folder + `/tmp`; network allows AI APIs + package/code hosts (`registry.npmjs.org:443`, `pypi.org:443`, `crates.io:443`, `github.com:443`).

#### 2. Web Browser *(e.g., Chromium, Brave, Firefox)*
- **Capabilities:** `display: true`, `gpu: true`, `audioPlayback: true`, `clipboard: true`, `desktopPortals: true`.
- **Browser note:** Appends `--proxy-server` hint automatically for Chromium/Electron apps when domain-filtered networking is enabled, and warns if an unsandboxed instance of the same browser is already running.
- **Presets:**
  1. **Safe Browsing (Recommended):** Write access limited to `~/Downloads` + isolated browser profile dir; personal home folders and `~/.ssh`/`~/.aws` hidden; open internet (`network.disabled: true` — preserves WebRTC/QUIC/downloads while isolating files & credentials).
  2. **Meetings & Calls Ready:** Same filesystem protection + open internet, plus microphone (`audioCapture: true`) and webcam (`videoCapture: true`).

#### 3. Audio / Music Production *(e.g., Ardour, Audacity, Reaper, Bitwig)*
- **Capabilities:** `display: true`, `gpu: true`, `audioPlayback: true`, `audioCapture: true`, `desktopPortals: true` *(audio input and output are **never** blocked in any preset)*.
- **Folder prompt:** Defaults to `~/Music` (plus optional extra samples/project folder).
- **Presets:**
  1. **Offline Studio (Recommended):** Full audio hardware + read/write `~/Music` (and chosen project folders); **no internet access** (`allowedDomains: []`).
  2. **Connected Studio:** Same audio + folder access, plus outbound HTTPS for plugin licensing, sample libraries, and updates.

#### 4. Video / Creative Studio *(e.g., Kdenlive, Blender, OBS Studio, GIMP)*
- **Capabilities:** `display: true`, `gpu: true`, `audioPlayback: true`, `audioCapture: true`, `videoCapture: true`, `desktopPortals: true`.
- **Folder prompt:** Defaults to `~/Videos` and `~/Pictures` (plus optional project folder).
- **Presets:**
  1. **Offline Studio (Recommended):** Full GPU/camera/mic + media folders; **no internet access**.
  2. **Streaming & Cloud:** Same hardware + media folders, plus internet access for streaming/publishing/assets.

#### 5. Productivity, Chat & Office *(e.g., Obsidian, LibreOffice, Slack, Discord)*
- **Capabilities:** `display: true`, `gpu: true`, `audioPlayback: true`, `clipboard: true`, `desktopPortals: true`.
- **Folder prompt:** Defaults to `~/Documents` (or chosen vault/workspace folder).
- **Presets:**
  1. **Documents Only — Offline:** Read/write chosen documents folder; **no internet**, no camera/mic. *(Great for local editors like LibreOffice/Obsidian.)*
  2. **Connected App:** Read/write chosen folder (`~/Downloads` / `~/Documents`) + internet access; no camera/mic.
  3. **Calls & Screen Share Ready:** Adds microphone (`audioCapture: true`) and camera (`videoCapture: true`).

#### 6. Command-Line Tool / Script *(TUI / CLI utilities)*
- **Capabilities:** `pty: true` *(all display, GPU, audio, video, clipboard, and portal capabilities `false`)*.
- **Folder prompt:** Asks user for target working folder.
- **Presets:**
  1. **Offline Read-Only (Recommended):** Can read chosen folder, writes limited to `/tmp`, **no internet**.
  2. **Offline Read/Write:** Can read and modify chosen folder + `/tmp`, **no internet**.
  3. **Connected Tool:** Can read/write chosen folder + `/tmp` + internet access.

#### 7. Background Service / MCP Server *(headless daemons & local tool servers)*
- **Capabilities:** All `false` (no display, no audio/video, no GPU, no `pty`).
- **Presets:**
  1. **Localhost Only (Recommended):** Scoped folder access + `localhost` / `127.0.0.1` (`allowLocalBinding: true` when serving a local port), no external internet.
  2. **API Connected:** Scoped folder access + user-specified API domains (`host:port`).

### Power-User Escape Hatch
Every preset screen includes a subtle **"Customize details..."** action that opens the Desktop HIG / Flatseal-style grouped editor (Switches for capabilities, folder list, and allowed domains) without forcing regular users to ever visit it.

---

## 3. Saved Profile Schema

Stored at `<app_config_dir>/profiles/<id>.json` (`~/.config/sandbox-it/profiles/<id>.json` on Linux, `~/Library/Application Support/sandbox-it/profiles/<id>.json` on macOS):

```jsonc
{
  "schemaVersion": 1,
  "id": "audacity-studio",
  "name": "Audacity",
  "appType": "gui", // "gui" | "tui" | "cli"
  "category": "audio-production",
  "presetId": "offline-studio",
  "customized": false,
  "icon": "audacity",
  "target": {
    "command": "/usr/bin/audacity",
    "parameters": [
      { "flag": "--version", "value": null }
    ],
    "args": ["--version"],
    "workingDir": "~/Music",
    "chromiumProxyHint": false
  },
  "launcher": {
    "installed": true,
    "path": "~/.local/share/applications/sandbox-it-audacity-studio.desktop"
  },
  "sandbox": {
    // Pure 1:1 SandboxRuntimeConfig passed to srt-sidecar --settings
    "capabilities": {
      "display": true,
      "gpu": true,
      "audioPlayback": true,
      "audioCapture": true,
      "videoCapture": false,
      "desktopPortals": true,
      "clipboard": false,
      "pty": false
    },
    "network": {
      "allowedDomains": [],
      "deniedDomains": []
    },
    "filesystem": {
      "denyRead": ["~/.ssh", "~/.aws", "~/.gnupg"],
      "allowWrite": ["~/Music", "/tmp"],
      "denyWrite": [".env"]
    },
    "credentials": {}
  }
}
```
Beside `<id>.json`, Sandbox-It writes `<app_config_dir>/runtime/<id>.sandbox.json` containing **only** the `sandbox` block (`SandboxRuntimeConfig`, strict Zod schema) so `srt-sidecar --settings` consumes it directly with zero extra keys.

---

## 4. System Tray & Launcher ↔ Tray Architecture

### 4.1 Tray Icon Visual Grammar (5 Unmistakable States)
Because system tray icons are tiny (`16–24 px`) across GNOME, KDE, Hyprland/Waybar/Quickshell, Sway, XFCE, and macOS, the icon uses a **monochrome shield silhouette** (adapting cleanly to light/dark panels) paired with **distinct inner glyph + small status dot** (so status is clear even for colorblind users):

| State | Shield Glyph | Status Dot | Meaning |
|---|---|---|---|
| **1. Idle** | Hollow shield outline | None | No sandboxed apps currently running. |
| **2. Strict / Offline** | Solid shield + **lock** | Subtle **green** | Active app running in its strictest / offline preset. |
| **3. Balanced / Custom** | Solid shield + **check** | Subtle **blue/accent** | Active app running with selective network/hardware access. |
| **4. Attention Needed** | Solid shield | **Amber/orange** | A live permission prompt is waiting, or actions were recently blocked (clears when viewed/answered). |
| **5. Temporarily Bypassed** | Slashed shield | **Red** | App was explicitly restarted **without** sandbox protection — persistent warning until closed or re-enabled. |

### 4.2 Tray Menu Layout
```text
● Audacity — Offline Studio (Strict)          (status header)
────────────────────────────────────────────
Switch Protection Level                    ▶  (submenu of presets for this app)
  ● Offline Studio (Strict)
  ○ Connected Studio (Balanced)
Disable Sandbox (Restart Unprotected)…        (or "Re-enable Sandbox (Restart)" when bypassed)
────────────────────────────────────────────
Pending: Allow api.example.com:443?        ▶  (only shown when an ask prompt is active)
2 actions blocked recently                    (opens app directly on Activity tab)
Open Audacity Settings…                       (opens app directly on Overview tab)
────────────────────────────────────────────
Other Running Apps (1)                     ▶  (only shown when >1 sandboxed app is running)
  OpenCode — Project Only
────────────────────────────────────────────
Open Sandbox-It
Quit Tray (keeps running apps alive)
```
- **Session safety on tray exit:** Quitting the Sandbox-It tray **never kills running sandboxed apps**—their `srt-sidecar` processes stay alive and protected (with pending asks failing closed).

### 4.3 Active App Selection in Tray
- **1 running sandboxed app:** Displayed directly at the top of the tray menu.
- **Multiple running sandboxed apps:** Most recently active app shown at the top, others under *Other Running Apps* — with progressive enhancement for focused-window auto-selection where the OS/WM supports it (X11 `_NET_ACTIVE_WINDOW`, Hyprland IPC, Sway IPC, macOS `NSWorkspace`).
- **0 running apps:** Shows idle shield + quick-launch list of configured apps.

### 4.4 Tray Actions & Honest OS Semantics
Because Linux (`bwrap` + `apply-seccomp`) and macOS (`sandbox-exec`) lock filesystem mounts, device nodes, and seccomp filters at process start, while `--control-fd` hot-swaps **network rules** live:
1. **Live Network Rule Allow (No Restart):** Answering a pending prompt or allowing a blocked domain updates `--control-fd` immediately.
2. **Switch Preset → Clean Restart:** Stops the running `srt-sidecar` cleanly via `SIGTERM` (so `SandboxManager.reset()` runs) and relaunches with the newly chosen preset.
3. **Disable Sandbox → Clean Restart Unprotected:** Restarts the target app directly outside `srt-sidecar` and switches the tray icon to the **Red Slashed Shield** until closed or re-enabled.
4. **Open Configuration:** Brings Sandbox-It to the front directly on that app's **Overview** (or **Activity**) tab.

### 4.5 Launcher ↔ Tray Wiring (Hybrid Standalone-Safe Bridge)
Native launchers (`.desktop` on Linux, `.app` on macOS) must launch apps **instantly without booting the Tauri WebView**, while still integrating with the tray, Activity logs, and live Prompts whenever Sandbox-It is running in the background:

- **Launcher command:** `sandbox-it --run <profile-id>` (parsed early in Rust `main()` **before** Tauri initializes any WebView or GTK window — `<5 ms` startup).
- **Bridge socket:** Sandbox-It's tray daemon listens on a per-user local Unix socket (`$XDG_RUNTIME_DIR/sandbox-it/daemon.sock` on Linux, `~/Library/Caches/sandbox-it/daemon.sock` on macOS; `0700` dir, `0600` socket).
- **Runtime behavior of `sandbox-it --run <profile-id>`:**
  1. **Always spawns `srt-sidecar` locally in the caller's environment/TTY** (so `Terminal=true` CLI/TUI apps like OpenCode keep their terminal stdin/stdout/stderr intact, and GUI apps inherit the launcher's exact `WAYLAND_DISPLAY`/`DISPLAY`/env!).
  2. **If the tray daemon socket is reachable:** Passes `--events-fd` and `--control-fd` (plus `--ask-network` if `prompts.enabled && prompts.network`) to `srt-sidecar` and relays those NDJSON streams over the local socket to the tray daemon — enabling live tray status, Activity logs, interactive network prompts, and tray-driven restarts for **both GUI and TUI/CLI shortcuts**.
  3. **If the tray daemon is NOT running (Standalone Fallback):** Invokes `srt-sidecar --settings <id>.sandbox.json -- <cmd> <args>` directly with zero GUI dependency — the app still launches fast and **100% sandboxed**.
  4. **If the tray daemon quits mid-session:** The local bridge drops cleanly, pending asks fail closed, and `srt-sidecar` continues running undisturbed until the app exits.
- **Optional autostart:** Offer a simple toggle in Sandbox-It app preferences: *"Run Sandbox-It in system tray at login"* (off or opt-in during first run) so desktop shortcuts automatically get tray integration.

---

## 5. Per-Application Page Architecture (Future-Proof 5-Tab Layout)

To keep each screen minimalistic and uncluttered—while ensuring future features never force a reorganization—every configured application uses a **Master–Detail** layout (searchable app list in the left sidebar; selected app in the main pane) with **5 orthogonal top-level tabs** (never nested tabs inside tabs):

```text
+--------------------+--------------------------------------------------------------+
| Sandbox-It   [+Add]| [Icon] Audacity  (Protected · Offline Studio)   [Launch] [...]
| [Search apps...  ] +--------------------------------------------------------------+
|                    | [Overview]  Permissions  Prompts  Activity (2)  Launch       |
| ● Audacity         +--------------------------------------------------------------+
| ○ OpenCode         |                                                              |
| ○ Firefox          |  (Single focused subject per tab — boxed preference rows,    |
|                    |   progressive disclosure for advanced details)               |
+--------------------+--------------------------------------------------------------+
```

| Tab | Mental Question It Answers | Contents & Future Growth Home |
|---|---|---|
| **1. Overview** *(default)* | *"How protected is it right now?"* | Active status, Launch/Stop, native launcher toggle, the **2–3 plain-English Preset cards**, 3-line plain-English permission summary, and any active platform warnings (e.g., Linux audio-not-separable, single-instance browser). Most non-technical users never need to leave this tab. |
| **2. Permissions** | *"What is it allowed to access?"* | Flatseal-style boxed cards (with drill-down/expandable sections as they grow): **Files & Folders**, **Network**, **Hardware & Desktop**, and **Advanced / Credentials** (masked secrets, custom `/dev` nodes, parent proxy, Git safe dirs). |
| **3. Prompts** | *"Should it ask me when blocked?"* | Master **"Ask when blocked"** switch (default **OFF**), per-capability prompt toggles (**Network**, **Files & Folders**), and resettable **Remembered Decisions** (*Always allowed* & *Never ask again*). |
| **4. Activity** | *"What did it try to do?"* | Filterable, bounded event log (`All` / `Blocked` / `Allowed`, Event Type chips, keyword search, timestamp sort, 1-click Allow). |
| **5. Launch** | *"How does it start?"* | Target executable/command, **Parameters** (Flag + optional Value rows), working directory, App Mode (`GUI`/`TUI`/`CLI`), Category, Chromium proxy hint, native `.desktop`/`.app` integration, and Reset / Remove danger zone. Future home for env vars & custom terminal emulator. |

---

## 6. Interactive Permission Prompts ("Ask When Blocked")

### Settings (Per-Application, Disabled by Default)
- **Master toggle:** `Ask when blocked` — **OFF** by default so non-technical users are never interrupted by popups unless they opt in.
- **Per-functionality toggles** (only active when master toggle is ON):
  - **Web / Network requests** (prompted per unique `host:port` / IP)
  - **Files & Folders** (prompted per unique path)
- **Remembered Decisions management:** Both **Always allow** grants and **Never ask again** mutes are listed in plain English inside the **Prompts** tab with per-item remove buttons and a **Reset remembered choices** action.

### Prompt Choices & Honest OS Capabilities

| Functionality | Available Prompt Actions | Technical Mechanism (`@bramvanoploo/sandbox-runtime`) |
|---|---|---|
| **Network** *(per `host:port` or IP)* | 1. **Never ask again** *(deny + mute future prompts; resettable)*<br>2. **Allow once** *(single request only)*<br>3. **Allow this session** *(in-memory until app exits)*<br>4. **Always allow** *(saved to profile; resettable)* | Uses `srt-sidecar --ask-network [--ask-timeout-ms <ms>] --events-fd <fd> --control-fd <fd>`:<br>• Sidecar emits `{"type":"ask_network","requestId","host","port","timestamp"}` on `--events-fd` (holding the connection open up to timeout, fail-closed on timeout/EOF).<br>• **Allow once:** GUI replies `{"type":"ask_response","requestId","allow":true}` on `--control-fd`.<br>• **Allow this session:** GUI sends updated `SandboxRuntimeConfig` (with `host:port` added to `allowedDomains`) + `ask_response` `allow: true`.<br>• **Always allow:** Same as session + persists to `<id>.json` and `<id>.sandbox.json`.<br>• **Never ask again:** Replies `allow: false`, records `host:port` in `prompts.mutedNetwork`, and auto-denies future prompts for that target immediately. Works live **without restarting the app**. |
| **Files & Folders** *(per unique path)* | 1. **Never ask again** *(mute future prompts; resettable)*<br>2. **Allow & Restart (This session)**<br>3. **Always allow & Restart** *(saved to profile; resettable)* | Linux `bwrap` mounts and macOS Seatbelt profiles are locked at process start, so **Allow once** without restarting is not technically possible. On Linux GUI apps where `display`, audio, or `desktopPortals` elevate `allowAllUnixSockets` (disabling `USER_NOTIF`), the *Files & Folders* prompt toggle is disabled with a clear 1-line explanation (*"Not available on Linux when Display or Audio is enabled — add folders under Permissions"*). |

### Profile Schema Additions (`<id>.json`)
```jsonc
"prompts": {
  "enabled": false,
  "network": false,
  "filesystem": false,
  "mutedNetwork": [],     // e.g. ["telemetry.example.com:443"]
  "mutedFilesystem": [],  // e.g. ["/home/user/.config/foo"]
  "alwaysAllowedNetwork": [],    // tracked separately so user can reset prompt-granted rules
  "alwaysAllowedFilesystem": []
}
```
- **Single Source of Truth invariant:** `sandbox` is always the compiled effective policy written to `<id>.sandbox.json`. Removing a rule in **Permissions** automatically removes any matching entry from `prompts.alwaysAllowed*`. Switching **Presets** in **Overview** resets `sandbox` to the new preset and clears `prompts.alwaysAllowed*` (prompting the user first if custom overrides exist).

---

## 7. Activity & Event Logs (Per-Application)

### UX Placement ("Accessible, Not In-Your-Face")
- Each application's page defaults to its clean **Overview / Protection** view.
- A secondary **`Activity Log`** tab (or collapsible drawer toggle) sits in the application header—hidden by default, 1 click away, showing only a subtle count pill when blocked actions have occurred (e.g., `Activity (3)`).

### Filtering, Sorting & Actions
- **Outcome filter (segmented tabs/pills):** `All` | `Blocked` | `Allowed`
  - **Blocked:** Live `violation` events streamed from `srt-sidecar --events-fd` (blocked network domains/ports/DNS-rebinding, blocked filesystem paths, seccomp/OS denials).
  - **Allowed:** Live `network_allowed` events emitted by `srt-sidecar --events-fd` (`{ "type": "network_allowed", "host", "port", "source": "allowlist" | "command-allowlist" | "ask-callback", "rule"?, "command"?, "timestamp" }`, emitted only after proxy hardening and DNS-rebinding checks succeed), plus user-approved rule grants (`config_updated`). Filesystem access remains blocked-only to preserve OS syscall performance.
- **Event Type filters (multi-select toggle chips covering every blockable/allowable kind):**
  - **Network:** Outbound domain/IP/port blocks (`allowlist`, `denied`, `port`, `malformed`, `dns-rebinding`) and allowed connections (`network_allowed`).
  - **Files:** Blocked file reads/writes (`kind: "filesystem"`). *(Note: On Linux GUI apps where `display`, audio, or `desktopPortals` elevate `allowAllUnixSockets`, show a 1-line inline note when `Files` is selected explaining that file blocking is still enforced by the sandbox even though live file-block telemetry is unavailable in that mode.)*
  - **System & Devices:** Blocked OS/IPC/syscall attempts (`kind: "seccomp"` on Linux such as Unix sockets/`AF_VSOCK`/`io_uring`, and unmapped macOS Seatbelt operations like `mach-lookup`/`iokit-open`).
  - **Session & Rules:** Sandbox startup + capability warnings (`ready`), live rule updates (`config_updated` / `config_error`), and process `exit`.
- **Keyword filter:** Instant text filter matching domain, port, file path, reason, matched rule, or raw message (`Ctrl+F` focuses the search box).
- **Sort by timestamp:** Toggle between **Newest first** (default) and **Oldest first**.
- **Actionable rows:** Each `Blocked` row offers a plain-English **Allow** button (live via `--control-fd` for network; updates profile + offers clean restart for filesystem).

### Size Limits & Performance Safeguards
To guarantee logs never bloat disk space or slow down the UI:
1. **Burst Coalescing (Deduplication):** Repeated identical events (e.g., an app retrying a blocked domain 50×/sec) collapse into a single entry with a `×N` badge and updated `lastSeen` timestamp within a short window (e.g., 5 seconds).
2. **Bounded Ring Buffer (In-Memory):** Rust holds a fixed-size ring buffer per app (default **1,000 coalesced entries**); oldest entries are automatically evicted.
3. **Capped Rotating Disk Log (Optional Persistence):** If persisted across restarts, each app writes to `<app_data_dir>/logs/<profile-id>.jsonl` capped at **2 MB max** (single rotation -> hard **4 MB** cap per app, auto-pruned after 7 days), with a **Clear Log** button.
4. **Batched IPC & Virtual Scrolling:**
   - Rust batches `--events-fd` events on a ~100–150 ms timer before pushing to Svelte, preventing UI freezes during noisy spikes.
   - The log table uses virtualized rendering (only visible rows mounted in the DOM) and stays unmounted until the user opens the `Activity Log` tab.

---

## 8. Phased Implementation Roadmap

1. **Milestone 1 — Foundation Scaffold** *(Plan ready in `docs/superpowers/plans/2026-12-16-tauri-sidecar-scaffold.md`)*
   - Tauri v2 + Svelte 5 + Tailwind v4 + `shadcn-svelte` + system theme adoption (XDG portal / Omarchy / KDE / GTK4 / macOS) + `srt-sidecar` build script + `--check-env` host diagnostics.
2. **Milestone 2 — Profile Engine, Categories & Presets**
   - Rust & TypeScript schema types (including `prompts` state), 7 categories + tailored preset generators, `<id>.json` + `<id>.sandbox.json` storage, CRUD commands.
3. **Milestone 3 — App Discovery, Guided Wizard & 5-Tab App Shell**
   - Linux `.desktop` scanner, native file browser dialog, `$PATH` + path Tab-autocomplete, Flag/Value parameters editor, 3-step guided setup wizard, and the 5-tab Master–Detail shell (`Overview` / `Permissions` / `Prompts` / `Activity` / `Launch`).
4. **Milestone 4 — Native Launchers, Live Sessions, Interactive Prompts, Activity Log & System Tray**
   - `.desktop` launcher generation, `--events-fd` / `--control-fd` live session manager, interactive permission prompt popups (`Never ask again` / `Allow once` / `Allow this session` / `Always allow`), bounded Activity Log viewer, preset restart / temporary bypass, and system tray menu + status icons.
5. **Milestone 5 — macOS Platform Adapter (Phase 2)**
   - `/Applications` `.app` discovery + `~/Applications` wrapper `.app` generator.

---

## 9. Review & Revision Notes
All core Phase 1 product UX, preset, prompt, activity log, system tray, and launcher-wiring decisions are documented and cross-checked against `@bramvanoploo/sandbox-runtime`.
- **One upstream engine prerequisite for Milestone 2/3 "Open Internet" presets:** Add `network.disabled: true` (mirroring `filesystem.disabled: true`) to `@bramvanoploo/sandbox-runtime` so Web Browser / Connected Studio / Streaming presets can sandbox filesystem, credentials, and hardware while leaving outbound TCP/UDP/WebRTC unrestricted.
- Sections **4.1–4.5** (Tray Icon States & Hybrid `--run` Launcher Bridge) remain open for revision anytime before Milestone 4 implementation.
