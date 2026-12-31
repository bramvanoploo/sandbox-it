# Profiles

A profile is the per-app configuration: metadata, launcher state, and the sandbox policy. The sandbox policy maps **1:1** to the runtime's `SandboxRuntimeConfig` — the GUI never translates platform-specific sandbox rules itself. One profile per application: creation is rejected when an existing profile shares the app identity (`appId`) or the same executable — for plain path commands and macOS bundle executables (trailing flags stripped) the canonicalized full path decides (two binaries sharing a basename are distinct apps; symlink and `~` aliases of one binary still collide), while wrapper commands (`flatpak run …`, bare names with flags) fall back to basename matching.

Stored at `~/.config/sandbox-it/profiles/<id>.json`; the resolved runtime config for a session is written to `~/.config/sandbox-it/runtime/<id>.json` and passed to the sidecar via `--settings`.

## Example

```jsonc
{
  "schemaVersion": 1,
  "id": "google-chrome",
  "name": "Google Chrome",
  "appType": "gui",              // gui | tui | cli
  "category": "web-browser",     // one of the 9 categories
  "presetId": "safe-browsing",   // active preset
  "customized": true,            // true once you edit beyond the preset
  "expertMode": false,           // UI-only: reveals expert controls; never part of the sandbox config
  "icon": "google-chrome",
  "target": {
    "command": "/usr/bin/google-chrome-stable",
    "parameters": [],            // extra CLI flags shown in Launch tab
    "args": [],
    "workingDir": "~/Downloads",
    "chromiumProxyHint": true    // pass --proxy-server to Chromium/Electron apps
  },
  "launcher": { "installed": false },
  "sandbox": {
    "capabilities": {
      "display": true, "gpu": true, "audioPlayback": true,
      "audioCapture": false, "videoCapture": false,
      "desktopPortals": true, "clipboard": true, "pty": false
    },
    "network": {
      "allowedDomains": ["www.google.com", "ogads-pa.clients6.google.com:443"],
      "deniedDomains": ["update.googleapis.com:443"]
    },
    "filesystem": {
      "denyRead": ["~/.ssh", "~/.aws", "~/.gnupg"],
      "allowWrite": ["~/Downloads", "/tmp"],
      "denyWrite": [".env"]
    }
  }
}
```

`network.allowedDomains` entries accept `domain`, `*.domain`, bare `host:port`, IPv4 and IPv6 (`::1`, `[::1]`) forms, plus `allowedPorts`/`deniedPorts`. "Open internet" is expressed as `network.disabled = true`, never a `*` wildcard. `credentials` (secret hiding via per-file/env-var `deny` or `mask` modes, plus plaintext injection) is editable in the Credentials tab; on macOS, file `mask` mode degrades to `deny` because Seatbelt cannot bind-mount masked files.

On macOS, `sandbox.capabilities` additionally supports Seatbelt-specific options: `allowBrowserProcess` (enabled on `web-browser` presets), `allowAppleEvents`, `enableWeakerNetworkIsolation`, and `allowProcessSignals`. `sandbox.network.allowMachLookup` is exposed in expert mode on macOS.

When resolving a runtime config on macOS, native GUI `.app` profiles automatically receive `allowWrite` entries for their `~/Library/{Application Support,Caches,Preferences}` directories; CLI/TUI profiles use isolated `XDG_*_HOME` directories instead.

Inference servers (`inferenceServers`, UI-only, `ai-agent` category) are managed by the Inference Servers card in the wizard's Inference step and the Network tab. Each `{serverId, host, port}` entry writes its allow rules into `network.allowedDomains` — loopback hosts get `localhost:port`, `127.0.0.1:port`, and `[::1]:port`; those rules are the enforcement truth. An explicit selection replaces the `local-offline` preset's loopback entries.

Backends (`backends`, editable in the Launch tab's Backends card) are processes launched **inside** the app's sandbox at launch time, each `{name, command}` where `command` is an argv array. A profile with declared backends launches through the declared-backends wrapper (backend + app share one sandbox); on macOS the launch's runtime config defaults `network.allowLocalBinding` to `true` unless the profile set it. The stored profile is never mutated.

Filesystem lists (`denyRead`, `allowRead`, `allowWrite`, `denyWrite`) accept plain strings or `{ "path": …, "literal": true }` entries (no glob expansion, no symlink resolution), editable in the Files & folders tab. Expert mode (`expertMode`, default `false`, UI-only) additionally exposes `filesystem.disabled`, `filesystem.allowGitConfig`, `network.allowLocalBinding`, `network.allowUnauthenticatedHttpProxy`, `network.allowAllUnixSockets`/`allowUnixSockets`, `filesystem.allowDevices`, and `telemetry.filesystem` (opt-out of file-block events in the Activity log); toggling it never marks the profile `customized`. The app shows seven tabs: **Overview**, **Files & folders**, **Network**, **Hardware & devices**, **Credentials**, **Activity**, **Launch**. A profile's `ownDataDirs` names the app's own data/config dirs — kept writable and protected from deny rules in the UI. They are seeded from the catalog's `own_data_dirs`, plus existence-checked dirs derived at creation from the app's name/binary/flatpak id (e.g. `~/.<Name>`, `~/.config/<Name>`, `~/.var/app/<id>`, `~/Library/Application Support/<Name>` on macOS), plus paths the user approves via the Activity tab's Allow action (read-only approvals join `allowRead` only; read+write approvals join both lists and are remembered in `ownDataDirs`). A blocked write to the app's own home folder — a direct child of `$HOME` named after the app, never a sensitive dir like `~/.ssh` — is allowed automatically without a prompt (the user is told which folder was added), and an explicit deny rule still wins. The identity layer lives in the profile, not in shared presets: it is re-merged into `allowWrite` on every preset apply, and a preset deny that exactly covers an own dir is dropped. `useHostAppData` (default `false`) skips the per-profile `XDG_*_HOME` redirect so apps keep using their real host data folders; it applies on Linux and on macOS CLI/TUI apps (configurable in the Add App wizard and the Launch tab). Capabilities its app type requires (display for GUI, PTY for TUI/CLI) are locked in the Hardware tab, and an already-broken profile shows a warning on Overview.

## Categories & presets

Nine categories — `ai-agent`, `web-browser`, `audio-production`, `video-creative`, `productivity-chat`, `system-utility`, `desktop-utility`, `cli-tool`, `background-service` — each with presets (23 total) defined in `src-tauri/src/profiles/presets.rs`. Presets come in `strict` / `balanced` / `open` protection levels and each category has a folder prompt label (e.g. "Downloads folder" for browsers). Every resolved preset passes the runtime's strict Zod validation before it is saved.

Catalog entries inherit from these categories and override only their deltas (see [docs/catalog.md](catalog.md)).

## Custom presets

Users can save a tuned sandbox config as a named, reusable preset. One JSON per preset in `~/.config/sandbox-it/presets/<id>.json` (store: `src-tauri/src/profiles/custom_presets.rs`):

```jsonc
{
  "id": "my-tuning",        // slugified name, collision-suffixed like profile ids
  "name": "My tuning",      // globally unique, enforced in Rust
  "scope": "category",      // "category" | "global"
  "categoryId": "web-browser", // required for "category", forbidden for "global"
  "config": { … }           // SandboxRuntimeConfig, stored verbatim
}
```

Scope rules: a `category`-scoped preset is only offered/applied to profiles in the same category; a `global` preset applies to any app. Profiles gain `customPresetId` when based on one — the config it stores becomes the baseline for the Files/Network/Hardware/Credentials "Modified" indication and per-field reset (a dangling id falls back to the built-in preset baseline).

Flows:

- **Save** (Overview tab, diff-based): offered when the profile's sandbox differs from its baseline; name + scope choice. If the profile is already based on a custom preset, saving updates that preset in place (`id` in the save input).
- **Apply**: wizard Protection step gets a "Custom presets" section (global + matching category-scoped; mutually exclusive with built-in presets); the Overview tab gets a custom presets card with apply (running sessions restart) and management rows — promote (category→global), demote (global→category, pick the category), delete — and auto-activates the preset the profile matches exactly (built-in before custom; no restart, since an exact match changes no config values).
- **Inference servers** never count as modifications: the diff normalizes loopback rules derived from the profile's inference picks.

Commands: `list_custom_presets`, `save_custom_preset`, `promote_custom_preset`, `demote_custom_preset`, `delete_custom_preset`, `apply_custom_preset_to_profile`, `restart_with_custom_preset`, `get_preset_baseline` (built-in baseline for the same indication).