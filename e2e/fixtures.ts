import { homedir } from 'node:os';
import { createTauriTest } from '@srsholmes/tauri-playwright';

// Mocked IPC for browser mode; tauri mode ignores these (the real app answers).
// Keys are the exact command strings from src/lib/api/*.
//
// Baselines for the two web-browser presets. E2E Browser is tuned past
// safe-browsing (one extra site + one extra writable folder); E2E Custom is
// based on a custom preset ("mine") and tuned past it (one extra site).
// Healthy GUI capabilities shared by fixtures and baselines so preset diffs stay
// clean (a capability-less gui profile reads as "broken": display required).
const caps = {
  display: true,
  gpu: true,
  audioPlayback: true,
  audioCapture: true,
  videoCapture: false,
  desktopPortals: true,
  clipboard: true,
  pty: false,
};

const safeBrowsing = {
  capabilities: caps,
  network: { allowedDomains: ['example.com:443'], deniedDomains: [] },
  filesystem: { denyRead: [], allowWrite: ['~/Downloads'], denyWrite: [] },
};

const offlineBrowsing = {
  capabilities: caps,
  network: { allowedDomains: [], deniedDomains: [] },
  filesystem: { denyRead: [], allowWrite: [], denyWrite: [] },
};

const mineConfig = {
  capabilities: caps,
  network: { allowedDomains: ['example.com:443', 'example.org:443'], deniedDomains: [] },
  filesystem: { denyRead: [], allowWrite: ['~/Downloads'], denyWrite: [] },
};

const prompts = {
  enabled: false,
  network: false,
  filesystem: false,
  mutedNetwork: [],
  mutedFilesystem: [],
  alwaysAllowedNetwork: [],
  alwaysAllowedFilesystem: [],
};

const clone = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T;

function makeProfile(id: string, name: string, extra: Record<string, unknown> = {}) {
  return {
    schemaVersion: 1,
    id,
    name,
    appType: 'gui',
    category: 'web-browser',
    presetId: 'safe-browsing',
    customized: true,
    target: { command: '/bin/true', parameters: [], args: [], chromiumProxyHint: false },
    launcher: { installed: true, path: '/bin/true' },
    ...extra,
  };
}

// safe-browsing + extra site + extra writable folder → 2 modifications.
const browserProfile = makeProfile('e2e-ui-browser', 'E2E Browser', {
  sandbox: {
    capabilities: caps,
    network: { allowedDomains: ['example.com:443', 'other.com:443'], deniedDomains: [] },
    filesystem: { denyRead: [], allowWrite: ['~/Downloads', '~/Projects'], denyWrite: [] },
  },
});

// Based on the custom preset "mine"; tuned past it by one site, matches no
// built-in preset exactly → no built-in entry highlighted.
const customProfile = makeProfile('e2e-custom', 'E2E Custom', {
  customPresetId: 'mine',
  sandbox: {
    capabilities: caps,
    network: { allowedDomains: ['example.com:443', 'extra.com:443'], deniedDomains: [] },
    filesystem: { denyRead: [], allowWrite: ['~/Downloads'], denyWrite: [] },
  },
});

// Tuned to equal offline-browsing exactly → that preset auto-activates.
const matchProfile = makeProfile('e2e-match', 'E2E Match', { sandbox: clone(offlineBrowsing) });

// Tuned to equal the custom preset "mine" exactly → it auto-activates.
const customMatchProfile = makeProfile('e2e-custom-match', 'E2E Custom Match', {
  sandbox: clone(mineConfig),
});

// Tuned back onto safe-browsing (its own preset) → customization clears.
const revertProfile = makeProfile('e2e-revert', 'E2E Revert', { sandbox: clone(safeBrowsing) });

// Legacy: equal to safe-browsing plus an old prompts block. The block is
// load-only now, so it must not suppress auto-apply.
const promptProfile = makeProfile('e2e-prompt', 'E2E Prompt', {
  prompts: { ...prompts, alwaysAllowedNetwork: ['allowed.com:443'] },
  sandbox: clone(safeBrowsing),
});

// Legacy: equal to offline-browsing (a different built-in than its stored
// safe-browsing) plus an old prompts block; applies the matched preset as
// usual.
const promptOfflineProfile = makeProfile('e2e-prompt-offline', 'E2E Prompt Offline', {
  prompts: { ...prompts, alwaysAllowedNetwork: ['allowed.com:443'] },
  sandbox: clone(offlineBrowsing),
});

// GUI with display granted: required capability on → Hardware switch locked.
// Declares an own data dir so the Files-tab deny guard has something to protect.
const compatProfile = makeProfile('e2e-compat', 'E2E Compat', {
  ownDataDirs: ['~/.config/E2E'],
  ownDataDirsResolved: [`${homedir()}/.config/E2E`],
  sandbox: {
    capabilities: caps,
    network: { allowedDomains: [], deniedDomains: [] },
    filesystem: { denyRead: [], allowWrite: ['~/.config/E2E'], denyWrite: [] },
  },
});

// GUI with display missing: required capability off → Hardware warns, Overview flags broken.
const displayOffProfile = makeProfile('e2e-no-display', 'E2E No Display', {
  sandbox: {
    capabilities: { ...caps, display: false },
    network: { allowedDomains: [], deniedDomains: [] },
    filesystem: { denyRead: [], allowWrite: [], denyWrite: [] },
  },
});

// Filesystem enforcement off: a deny covering an own dir has no effect, so Overview
// must NOT flag it (guards against a false "can't run" warning).
const fsDisabledProfile = makeProfile('e2e-fs-disabled', 'E2E FS Disabled', {
  ownDataDirs: ['~/.config/E2E'],
  sandbox: {
    capabilities: caps,
    network: { allowedDomains: [], deniedDomains: [] },
    filesystem: { disabled: true, denyRead: ['~/.config/E2E'], allowWrite: ['~/.config/E2E'], denyWrite: [] },
  },
});

// A hidden region: a write-blocked target under denyRead offers a dropdown
// ("Allow write" / "Allow read and write"), because a write-only grant cannot
// restore reads on macOS.
const hiddenProfile = makeProfile('e2e-hidden', 'E2E Hidden', {
  sandbox: {
    capabilities: caps,
    network: { allowedDomains: [], deniedDomains: [] },
    filesystem: { denyRead: ['~/E2E-Hidden'], allowWrite: [], denyWrite: [] },
  },
});

const profiles = [
  browserProfile,
  customProfile,
  matchProfile,
  customMatchProfile,
  revertProfile,
  promptProfile,
  promptOfflineProfile,
  compatProfile,
  displayOffProfile,
  fsDisabledProfile,
  hiddenProfile,
];

const customPresets = [
  { id: 'mine', name: 'Mine', scope: 'global', categoryId: null, config: mineConfig },
  // Equals offline-browsing exactly: a profile matching both must take the
  // built-in, never this custom preset (pins the built-in-wins race fix).
  { id: 'twin', name: 'Twin', scope: 'global', categoryId: null, config: offlineBrowsing },
];

const session = {
  profileId: browserProfile.id,
  profileName: browserProfile.name,
  pid: 4242,
  mode: 'sandboxed',
  presetId: 'safe-browsing',
  startedAt: new Date().toISOString(),
  blockedCount: 0,
};

// Two blocked entries (counts 2 + 1) so the Activity tab badge must sum to 3.
const activity = [
  {
    id: 1,
    profileId: browserProfile.id,
    timestamp: new Date().toISOString(),
    lastSeen: new Date().toISOString(),
    count: 2,
    outcome: 'blocked',
    kind: 'network',
    target: 'example.com',
    reason: 'domain not allowed',
    rule: null,
    rawLine: 'blocked example.com',
  },
  {
    id: 2,
    profileId: browserProfile.id,
    timestamp: new Date().toISOString(),
    lastSeen: new Date().toISOString(),
    count: 1,
    outcome: 'blocked',
    kind: 'files',
    target: '/etc/shadow',
    reason: 'write denied',
    rule: null,
    rawLine: 'blocked /etc/shadow',
  },
];

const updateAvailable = {
  status: 'available',
  current: '0.4.1',
  latest: '0.4.2',
  selfUpdate: false,
  htmlUrl: 'https://github.com/bramvanoploo/sandbox-it/releases',
  error: null,
  dismissed: false,
};

export const { test, expect } = createTauriTest({
  devUrl: 'http://localhost:1420',
  tauriCommand: 'pnpm tauri dev',
  tauriFeatures: ['e2e-testing'],
  startTimeout: 300,
  // Mock handlers are stringified into the page; closures don't survive, so
  // shared fixtures ride in ipcContext as globals.
  ipcContext: {
    E2E_BROWSER: browserProfile,
    E2E_CUSTOM: customProfile,
    E2E_MATCH: matchProfile,
    E2E_CUSTOM_MATCH: customMatchProfile,
    E2E_REVERT: revertProfile,
    E2E_PROMPT: promptProfile,
    E2E_PROMPT_OFFLINE: promptOfflineProfile,
    E2E_PROFILES: profiles,
    E2E_SESSION: session,
    E2E_ACTIVITY: activity,
    E2E_SAFE: safeBrowsing,
    E2E_OFFLINE: offlineBrowsing,
    E2E_CUSTOM_PRESETS: customPresets,
    E2E_UPDATE: updateAvailable,
  },
  ipcMocks: {
    get_app_settings: () => ({
      start_on_login: false,
      start_hidden: false,
      close_to_tray: false,
      per_app_tray_icons: false,
      scale: 1,
      theme_mode: 'system-full',
      background_animation: 'static',
      update_checks: true,
    }),
    get_system_theme: () => ({
      colorScheme: 'light',
      accentColor: null,
      source: 'browser-fallback',
      palette: null,
    }),
    check_env: () => ({
      version: '0.0.0',
      dependencies: { errors: [], warnings: [] },
      hostEnvironment: { platform: 'macos' },
    }),
    list_categories: () => [
      {
        id: 'web-browser',
        label: 'Web browser',
        description: 'Web browsers',
        defaultAppType: 'gui',
        folderPromptLabel: 'Downloads folder',
        defaultFolders: ['~/Downloads'],
        presets: [
          {
            id: 'safe-browsing',
            label: 'Safe Browsing',
            summary: 'Full web access and Downloads folder.',
            protectionLevel: 'balanced',
            recommended: true,
          },
          {
            id: 'offline-browsing',
            label: 'Offline Browsing',
            summary: 'No internet access.',
            protectionLevel: 'strict',
            recommended: false,
          },
        ],
      },
    ],
    list_profiles: () => ({ profiles: E2E_PROFILES, warnings: [] }),
    list_sessions: () => [],
    list_activity: () => E2E_ACTIVITY,
    get_preset_baseline: (args) =>
      args?.presetId === 'offline-browsing' ? E2E_OFFLINE : E2E_SAFE,
    // Generic: the named profile comes back with the requested preset/custom preset applied.
    apply_preset_to_profile: (args) => ({
      ...E2E_PROFILES.find((p) => p.id === args?.id),
      presetId: args?.presetId,
      customized: false,
    }),
    apply_custom_preset_to_profile: (args) => ({
      ...E2E_PROFILES.find((p) => p.id === args?.id),
      customPresetId: args?.presetId,
      customized: false,
    }),
    // Plugin-internal invoke fired by the webview; harmless, keep the trace clean.
    'plugin:webview|set_webview_zoom': () => null,
    list_custom_presets: () => E2E_CUSTOM_PRESETS,
    check_launch_conflicts: () => [],
    allow_blocked_path: () => undefined,
    launch_app: () => E2E_SESSION,
    get_update_state: () => E2E_UPDATE,
    dismiss_update: () => undefined,
    get_post_update_state: () => ({
      needsOverlay: false,
      version: '0.4.1',
      notes: '',
      htmlUrl: 'https://github.com/bramvanoploo/sandbox-it/releases',
    }),
    set_app_settings: () => undefined,
  },
});

export { session };