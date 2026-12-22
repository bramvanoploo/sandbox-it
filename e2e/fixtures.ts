import { createTauriTest } from '@srsholmes/tauri-playwright';

// Mocked IPC for browser mode; tauri mode ignores these (the real app answers).
// Keys are the exact command strings from src/lib/api/*.
//
// Baselines for the two web-browser presets. E2E Browser is tuned past
// safe-browsing (one extra site + one extra writable folder); E2E Custom is
// based on a custom preset ("mine") and tuned past it (one extra site).
const safeBrowsing = {
  network: { allowedDomains: ['example.com:443'], deniedDomains: [] },
  filesystem: { denyRead: [], allowWrite: ['~/Downloads'], denyWrite: [] },
};

const offlineBrowsing = {
  network: { allowedDomains: [], deniedDomains: [] },
  filesystem: { denyRead: [], allowWrite: [], denyWrite: [] },
};

const mineConfig = {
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

// safe-browsing + extra site + extra writable folder → 2 modifications.
const browserProfile = {
  schemaVersion: 1,
  id: 'e2e-ui-browser',
  name: 'E2E Browser',
  appType: 'gui',
  category: 'web-browser',
  presetId: 'safe-browsing',
  customized: true,
  target: { command: '/bin/true', parameters: [], args: [], chromiumProxyHint: false },
  launcher: { installed: true, path: '/bin/true' },
  prompts,
  sandbox: {
    network: { allowedDomains: ['example.com:443', 'other.com:443'], deniedDomains: [] },
    filesystem: { denyRead: [], allowWrite: ['~/Downloads', '~/Projects'], denyWrite: [] },
  },
};

// Based on the custom preset "mine"; tuned past it by one site, matches no
// built-in preset exactly → no built-in entry highlighted.
const customProfile = {
  schemaVersion: 1,
  id: 'e2e-custom',
  name: 'E2E Custom',
  appType: 'gui',
  category: 'web-browser',
  presetId: 'safe-browsing',
  customized: true,
  customPresetId: 'mine',
  target: { command: '/bin/true', parameters: [], args: [], chromiumProxyHint: false },
  launcher: { installed: true, path: '/bin/true' },
  prompts,
  sandbox: {
    network: { allowedDomains: ['example.com:443', 'extra.com:443'], deniedDomains: [] },
    filesystem: { denyRead: [], allowWrite: ['~/Downloads'], denyWrite: [] },
  },
};

// Tuned to equal offline-browsing exactly → that preset auto-activates.
const matchProfile = {
  schemaVersion: 1,
  id: 'e2e-match',
  name: 'E2E Match',
  appType: 'gui',
  category: 'web-browser',
  presetId: 'safe-browsing',
  customized: true,
  target: { command: '/bin/true', parameters: [], args: [], chromiumProxyHint: false },
  launcher: { installed: true, path: '/bin/true' },
  prompts,
  sandbox: JSON.parse(JSON.stringify(offlineBrowsing)),
};

// Tuned to equal the custom preset "mine" exactly → it auto-activates.
const customMatchProfile = {
  schemaVersion: 1,
  id: 'e2e-custom-match',
  name: 'E2E Custom Match',
  appType: 'gui',
  category: 'web-browser',
  presetId: 'safe-browsing',
  customized: true,
  target: { command: '/bin/true', parameters: [], args: [], chromiumProxyHint: false },
  launcher: { installed: true, path: '/bin/true' },
  prompts,
  sandbox: JSON.parse(JSON.stringify(mineConfig)),
};

// Tuned back onto safe-browsing (its own preset) → customization clears.
const revertProfile = {
  schemaVersion: 1,
  id: 'e2e-revert',
  name: 'E2E Revert',
  appType: 'gui',
  category: 'web-browser',
  presetId: 'safe-browsing',
  customized: true,
  target: { command: '/bin/true', parameters: [], args: [], chromiumProxyHint: false },
  launcher: { installed: true, path: '/bin/true' },
  prompts,
  sandbox: JSON.parse(JSON.stringify(safeBrowsing)),
};

// Equal to safe-browsing but carries prompt overrides: auto-apply must NOT fire,
// because the apply commands clear the allow-list without a confirm banner.
const promptProfile = {
  schemaVersion: 1,
  id: 'e2e-prompt',
  name: 'E2E Prompt',
  appType: 'gui',
  category: 'web-browser',
  presetId: 'safe-browsing',
  customized: true,
  target: { command: '/bin/true', parameters: [], args: [], chromiumProxyHint: false },
  launcher: { installed: true, path: '/bin/true' },
  prompts: { ...prompts, alwaysAllowedNetwork: ['allowed.com:443'] },
  sandbox: JSON.parse(JSON.stringify(safeBrowsing)),
};

// Equal to offline-browsing (a different built-in than its stored safe-browsing)
// with prompt overrides: auto-apply suppressed, and the save card must diff
// against the matched preset (empty → hidden), not the stored one.
const promptOfflineProfile = {
  schemaVersion: 1,
  id: 'e2e-prompt-offline',
  name: 'E2E Prompt Offline',
  appType: 'gui',
  category: 'web-browser',
  presetId: 'safe-browsing',
  customized: true,
  target: { command: '/bin/true', parameters: [], args: [], chromiumProxyHint: false },
  launcher: { installed: true, path: '/bin/true' },
  prompts: { ...prompts, alwaysAllowedNetwork: ['allowed.com:443'] },
  sandbox: JSON.parse(JSON.stringify(offlineBrowsing)),
};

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
  pendingAskCount: 0,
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
    reason: 'read denied',
    rule: null,
    rawLine: 'blocked /etc/shadow',
  },
];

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
    E2E_SESSION: session,
    E2E_ACTIVITY: activity,
    E2E_SAFE: safeBrowsing,
    E2E_OFFLINE: offlineBrowsing,
    E2E_CUSTOM_PRESETS: customPresets,
  },
  ipcMocks: {
    get_app_settings: () => ({
      start_on_login: false,
      start_hidden: false,
      close_to_tray: false,
      per_app_tray_icons: false,
      scale: 1,
      theme_mode: 'system-full',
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
    list_profiles: () => [
      E2E_BROWSER,
      E2E_CUSTOM,
      E2E_MATCH,
      E2E_CUSTOM_MATCH,
      E2E_REVERT,
      E2E_PROMPT,
      E2E_PROMPT_OFFLINE,
    ],
    list_sessions: () => [],
    list_activity: () => E2E_ACTIVITY,
    get_preset_baseline: (args) =>
      args?.presetId === 'offline-browsing' ? E2E_OFFLINE : E2E_SAFE,
    apply_preset_to_profile: (args) =>
      args?.id === 'e2e-match'
        ? { ...E2E_MATCH, presetId: 'offline-browsing', customized: false }
        : { ...E2E_REVERT, customized: false },
    apply_custom_preset_to_profile: () => ({ ...E2E_CUSTOM_MATCH, customPresetId: 'mine', customized: false }),
    // Plugin-internal invoke fired by the webview; harmless, keep the trace clean.
    'plugin:webview|set_webview_zoom': () => null,
    list_pending_asks: () => [],
    list_custom_presets: () => E2E_CUSTOM_PRESETS,
    check_launch_conflicts: () => [],
    launch_app: () => E2E_SESSION,
  },
});

export { session };