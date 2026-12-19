# Profiles

A profile is the per-app configuration: metadata, launcher state, prompt policy, and the sandbox policy. The sandbox policy maps **1:1** to the runtime's `SandboxRuntimeConfig` — the GUI never translates platform-specific sandbox rules itself. One profile per application: creation is rejected when an existing profile shares the app identity (`appId`) or command basename.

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
  "inferenceServers": [          // UI-only: ai-agent inference picker; rules live in allowedDomains
    { "serverId": "ollama", "host": "localhost", "port": 11434 }
  ],
  "icon": "google-chrome",
  "target": {
    "command": "/usr/bin/google-chrome-stable",
    "parameters": [],            // extra CLI flags shown in Launch tab
    "args": [],
    "workingDir": "~/Downloads",
    "chromiumProxyHint": true    // pass --proxy-server to Chromium/Electron apps
  },
  "launcher": { "installed": false },
  "prompts": {
    "enabled": true,
    "network": true, "filesystem": false,
    "mutedNetwork": [], "mutedFilesystem": [],
    "alwaysAllowedNetwork": [], "alwaysAllowedFilesystem": []
  },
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

`network.allowedDomains` entries accept `domain`, `*.domain`, bare `host:port`, IPv4 and IPv6 (`::1`, `[::1]`) forms, plus `allowedPorts`/`deniedPorts`. "Open internet" is expressed as `network.disabled = true`, never a `*` wildcard. `credentials` (secret hiding via per-file/env-var `deny` or `mask` modes, plus plaintext injection) is editable in the Credentials tab.

Inference servers (`inferenceServers`, UI-only, `ai-agent` category) are managed by the Inference Servers card in the wizard's Protection step and the Network tab. Each `{serverId, host, port}` entry writes its allow rules into `network.allowedDomains` — loopback hosts get both `localhost:port` and `127.0.0.1:port`; those rules are the enforcement truth. An explicit selection replaces the `local-offline` preset's loopback entries.

Filesystem lists (`denyRead`, `allowRead`, `allowWrite`, `denyWrite`) accept plain strings or `{ "path": …, "literal": true }` entries (no glob expansion, no symlink resolution), editable in the Files & folders tab. Expert mode (`expertMode`, default `false`, UI-only) additionally exposes `filesystem.disabled`, `filesystem.allowGitConfig`, `network.allowLocalBinding`, `network.allowUnauthenticatedHttpProxy`, `network.allowAllUnixSockets`/`allowUnixSockets`, and `filesystem.allowDevices`; toggling it never marks the profile `customized`. The app shows eight tabs: **Overview**, **Files & folders**, **Network**, **Hardware & devices**, **Credentials**, **Prompts**, **Activity**, **Launch**.

## Categories & presets

Nine categories — `ai-agent`, `web-browser`, `audio-production`, `video-creative`, `productivity-chat`, `system-utility`, `desktop-utility`, `cli-tool`, `background-service` — each with presets (23 total) defined in `src-tauri/src/profiles/presets.rs`. Presets come in `strict` / `balanced` / `open` protection levels and each category has a folder prompt label (e.g. "Downloads folder" for browsers). Every resolved preset passes the runtime's strict Zod validation before it is saved.

Catalog entries inherit from these categories and override only their deltas (see [docs/catalog.md](catalog.md)).