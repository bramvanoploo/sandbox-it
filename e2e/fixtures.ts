import { createTauriTest } from '@srsholmes/tauri-playwright';

// Mocked IPC for browser mode; tauri mode ignores these (the real app answers).
// Keys are the exact command strings from src/lib/api/*.
const profile = {
  schemaVersion: 1,
  id: 'e2e-ui-browser',
  name: 'E2E Browser',
  appType: 'gui',
  category: 'web-browser',
  presetId: 'standard',
  customized: false,
  target: { command: '/bin/true', parameters: [], args: [], chromiumProxyHint: false },
  launcher: { installed: true, path: '/bin/true' },
  prompts: {
    enabled: false,
    network: false,
    filesystem: false,
    mutedNetwork: [],
    mutedFilesystem: [],
    alwaysAllowedNetwork: [],
  },
  sandbox: {
    network: { allowedDomains: [], deniedDomains: [] },
    filesystem: { denyRead: [], allowWrite: [], denyWrite: [] },
  },
};

const session = {
  profileId: profile.id,
  profileName: profile.name,
  pid: 4242,
  mode: 'sandboxed',
  presetId: 'standard',
  startedAt: new Date().toISOString(),
  blockedCount: 0,
  pendingAskCount: 0,
};

export const { test, expect } = createTauriTest({
  devUrl: 'http://localhost:1420',
  tauriCommand: 'pnpm tauri dev',
  tauriFeatures: ['e2e-testing'],
  startTimeout: 300,
  // Mock handlers are stringified into the page; closures don't survive, so
  // shared fixtures ride in ipcContext as globals.
  ipcContext: { E2E_PROFILE: profile, E2E_SESSION: session },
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
        folderPromptLabel: 'Profile folder',
        presets: [],
      },
    ],
    list_profiles: () => [E2E_PROFILE],
    list_sessions: () => [],
    list_pending_asks: () => [],
    list_custom_presets: () => [],
    check_launch_conflicts: () => [],
    launch_app: () => E2E_SESSION,
  },
});

export { session };