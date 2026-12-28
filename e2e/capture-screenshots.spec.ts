import { mkdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { createTauriTest } from '@srsholmes/tauri-playwright';

const { version: APP_VERSION } = JSON.parse(
  readFileSync(resolve(process.cwd(), 'package.json'), 'utf8'),
) as { version: string };
const OUT_ROOT = resolve(process.cwd(), 'website/public/screenshots');
mkdirSync(resolve(OUT_ROOT, 'dark'), { recursive: true });
mkdirSync(resolve(OUT_ROOT, 'light'), { recursive: true });

const clone = <T>(v: T): T => JSON.parse(JSON.stringify(v)) as T;

const aiCaps = {
  display: false,
  gpu: false,
  audioPlayback: false,
  audioCapture: false,
  videoCapture: false,
  desktopPortals: false,
  clipboard: false,
  pty: true,
};

const browserCaps = {
  display: true,
  gpu: true,
  audioPlayback: true,
  audioCapture: false,
  videoCapture: false,
  desktopPortals: true,
  clipboard: true,
  pty: false,
};

const localCodingBaseline = {
  capabilities: aiCaps,
  network: {
    allowedDomains: ['api.anthropic.com:443'],
    deniedDomains: [],
  },
  filesystem: {
    denyRead: ['~/.ssh', '~/.aws'],
    allowWrite: ['~/Projects/my-app', '~/.claude'],
    denyWrite: [],
  },
  credentials: {
    files: [
      { path: '~/.ssh', mode: 'deny' },
      { path: '~/.aws', mode: 'deny' },
      { path: '~/.config/gcloud', mode: 'deny' },
    ],
    envVars: [
      { name: 'AWS_SECRET_ACCESS_KEY', mode: 'deny' },
      { name: 'GITHUB_TOKEN', mode: 'mask' },
    ],
  },
};

const strictLocalBaseline = {
  capabilities: aiCaps,
  network: { allowedDomains: [], deniedDomains: [] },
  filesystem: {
    denyRead: ['~/.ssh', '~/.aws', '~/Documents'],
    allowWrite: ['~/Projects/my-app'],
    denyWrite: [],
  },
};

const safeBrowsingBaseline = {
  capabilities: browserCaps,
  network: {
    allowedDomains: ['*'],
    deniedDomains: [],
  },
  filesystem: {
    denyRead: ['~/.ssh', '~/.aws'],
    allowWrite: ['~/Downloads', '~/.config/google-chrome'],
    denyWrite: [],
  },
};

const offlineBrowsingBaseline = {
  capabilities: browserCaps,
  network: { allowedDomains: [], deniedDomains: [] },
  filesystem: {
    denyRead: ['~/.ssh', '~/.aws'],
    allowWrite: ['~/.config/google-chrome'],
    denyWrite: [],
  },
};

const meetingsBaseline = {
  capabilities: { ...browserCaps, audioCapture: true, videoCapture: true },
  network: { allowedDomains: ['*'], deniedDomains: [] },
  filesystem: {
    denyRead: ['~/.ssh', '~/.aws'],
    allowWrite: ['~/Downloads', '~/.config/google-chrome'],
    denyWrite: [],
  },
};

const claudeProfile = {
  schemaVersion: 1,
  id: 'claude-code',
  name: 'Claude Code',
  appType: 'tui',
  category: 'ai-agent',
  presetId: 'local-coding',
  customized: true,
  ownDataDirs: ['~/.claude'],
  ownDataDirsResolved: ['/home/alex/.claude'],
  inferenceServers: [{ serverId: 'ollama', host: 'localhost', port: 11434 }],
  backends: [{ name: 'Ollama Local', command: ['ollama', 'serve'] }],
  target: {
    command: 'claude',
    parameters: [],
    args: [],
    workingDir: '~/Projects/my-app',
    chromiumProxyHint: false,
  },
  launcher: {
    installed: true,
    path: '~/.local/share/applications/sandbox-it-claude-code.desktop',
  },
  sandbox: {
    ...clone(localCodingBaseline),
    network: {
      allowedDomains: ['api.anthropic.com:443', 'localhost:11434', '127.0.0.1:11434', '[::1]:11434'],
      deniedDomains: ['telemetry.example.invalid:443'],
    },
  },
};

const chromeProfile = {
  schemaVersion: 1,
  id: 'google-chrome',
  name: 'Google Chrome',
  appType: 'gui',
  category: 'web-browser',
  presetId: 'safe-browsing',
  customized: true,
  ownDataDirs: ['~/.config/google-chrome'],
  ownDataDirsResolved: ['/home/alex/.config/google-chrome'],
  target: {
    command: '/usr/bin/google-chrome-stable',
    parameters: [],
    args: [],
    chromiumProxyHint: true,
  },
  launcher: {
    installed: true,
    path: '~/.local/share/applications/sandbox-it-google-chrome.desktop',
  },
  sandbox: {
    ...clone(safeBrowsingBaseline),
    network: {
      allowedDomains: ['github.com:443', 'docs.rs:443', 'developer.mozilla.org:443'],
      deniedDomains: [],
    },
  },
};

const discordProfile = {
  schemaVersion: 1,
  id: 'discord',
  name: 'Discord',
  appType: 'gui',
  category: 'productivity-chat',
  presetId: 'text-only',
  customized: false,
  ownDataDirs: ['~/.config/discord'],
  target: { command: '/usr/bin/discord', parameters: [], args: [], chromiumProxyHint: false },
  launcher: { installed: false, path: null },
  sandbox: clone(safeBrowsingBaseline),
};

const obsProfile = {
  schemaVersion: 1,
  id: 'obs-studio',
  name: 'OBS Studio',
  appType: 'gui',
  category: 'video-creative',
  presetId: 'recording',
  customized: false,
  ownDataDirs: ['~/.config/obs-studio'],
  target: { command: '/usr/bin/obs', parameters: [], args: [], chromiumProxyHint: false },
  launcher: { installed: false, path: null },
  sandbox: clone(meetingsBaseline),
};

const profiles = [claudeProfile, chromeProfile, discordProfile, obsProfile];

const categories = [
  {
    id: 'ai-agent',
    label: 'AI Agent / Coding Assistant',
    description: 'Coding agents, harnesses, and local AI assistants.',
    defaultAppType: 'tui',
    folderPromptLabel: 'Project folder',
    defaultFolders: ['~/Projects'],
    presets: [
      {
        id: 'strict-local',
        label: 'Strict Local Only',
        summary: 'No cloud access; only your chosen project folder and local AI servers.',
        protectionLevel: 'strict',
        recommended: false,
      },
      {
        id: 'local-coding',
        label: 'Local Coding',
        summary: 'Project folder writable, SSH and cloud keys hidden, chosen AI endpoints allowed.',
        protectionLevel: 'balanced',
        recommended: true,
      },
      {
        id: 'cloud-agent',
        label: 'Cloud Assistant',
        summary: 'Project folder writable with full HTTPS access for cloud models.',
        protectionLevel: 'open',
        recommended: false,
      },
    ],
  },
  {
    id: 'web-browser',
    label: 'Web browser',
    description: 'Desktop browsers and web apps.',
    defaultAppType: 'gui',
    folderPromptLabel: 'Downloads folder',
    defaultFolders: ['~/Downloads'],
    presets: [
      {
        id: 'safe-browsing',
        label: 'Safe Browsing',
        summary: 'Web access and Downloads folder; personal home folders, mic, and camera blocked.',
        protectionLevel: 'balanced',
        recommended: true,
      },
      {
        id: 'meetings-ready',
        label: 'Meetings & Calls Ready',
        summary: 'Same file protection as Safe Browsing, plus microphone and webcam access.',
        protectionLevel: 'open',
        recommended: false,
      },
      {
        id: 'offline-browsing',
        label: 'Offline Browsing',
        summary: 'No internet access; mic, camera, and personal home folders blocked.',
        protectionLevel: 'strict',
        recommended: false,
      },
    ],
  },
  {
    id: 'productivity-chat',
    label: 'Chat & Messaging',
    description: 'Messaging apps, email, and team chat.',
    defaultAppType: 'gui',
    folderPromptLabel: 'Downloads folder',
    defaultFolders: ['~/Downloads'],
    presets: [
      {
        id: 'text-only',
        label: 'Text Only',
        summary: 'Chat over the network with webcam and microphone turned off.',
        protectionLevel: 'balanced',
        recommended: true,
      },
    ],
  },
  {
    id: 'video-creative',
    label: 'Video & Creative',
    description: 'Streaming, recording, and creative tools.',
    defaultAppType: 'gui',
    folderPromptLabel: 'Media folder',
    defaultFolders: ['~/Videos'],
    presets: [
      {
        id: 'recording',
        label: 'Local Recording',
        summary: 'Screen, audio, and GPU access with network kept restricted.',
        protectionLevel: 'balanced',
        recommended: true,
      },
    ],
  },
];

const sessions = [
  {
    profileId: 'claude-code',
    profileName: 'Claude Code',
    pid: 18420,
    mode: 'sandboxed',
    presetId: 'local-coding',
    startedAt: new Date('2026-12-28T09:15:00Z').toISOString(),
    blockedCount: 6,
  },
];

const activity = [
  {
    id: 1,
    profileId: 'claude-code',
    timestamp: new Date('2026-12-28T09:18:12Z').toISOString(),
    lastSeen: new Date('2026-12-28T09:19:02Z').toISOString(),
    count: 3,
    outcome: 'blocked',
    kind: 'network',
    target: 'telemetry.example.invalid:443',
    reason: 'domain not in allowlist',
    rule: null,
    rawLine: 'DENY net telemetry.example.invalid:443',
  },
  {
    id: 2,
    profileId: 'claude-code',
    timestamp: new Date('2026-12-28T09:18:24Z').toISOString(),
    lastSeen: new Date('2026-12-28T09:18:40Z').toISOString(),
    count: 2,
    outcome: 'blocked',
    kind: 'files',
    target: '~/.ssh/id_ed25519',
    reason: 'credential path denied',
    rule: '~/.ssh',
    rawLine: 'DENY read ~/.ssh/id_ed25519',
  },
  {
    id: 3,
    profileId: 'claude-code',
    timestamp: new Date('2026-12-28T09:18:30Z').toISOString(),
    lastSeen: new Date('2026-12-28T09:18:30Z').toISOString(),
    count: 1,
    outcome: 'blocked',
    kind: 'files',
    target: '~/.aws/credentials',
    reason: 'credential path denied',
    rule: '~/.aws',
    rawLine: 'DENY read ~/.aws/credentials',
  },
  {
    id: 4,
    profileId: 'claude-code',
    timestamp: new Date('2026-12-28T09:16:05Z').toISOString(),
    lastSeen: new Date('2026-12-28T09:19:10Z').toISOString(),
    count: 5,
    outcome: 'allowed',
    kind: 'network',
    target: 'localhost:11434',
    reason: 'allowed inference server',
    rule: 'localhost:11434',
    rawLine: 'ALLOW net localhost:11434',
  },
];

const customPresets = [
  {
    id: 'work-ai-strict',
    name: 'Work AI Strict',
    scope: 'category',
    categoryId: 'ai-agent',
    config: strictLocalBaseline,
  },
];

const installedApps = [
  {
    id: 'claude-code.desktop',
    name: 'Claude Code',
    command: 'claude',
    args: [],
    icon: null,
    terminal: true,
    desktopFile: '/usr/share/applications/claude-code.desktop',
    categories: ['Development'],
    keywords: ['ai', 'agent', 'coding'],
    mimeTypes: [],
    comment: 'AI coding assistant in your terminal',
    macosLaunchBlocked: false,
    macosLaunchNote: null,
  },
  {
    id: 'firefox.desktop',
    name: 'Firefox',
    command: 'firefox',
    args: [],
    icon: null,
    terminal: false,
    desktopFile: '/usr/share/applications/firefox.desktop',
    categories: ['Network', 'WebBrowser'],
    keywords: ['browser', 'web'],
    mimeTypes: ['text/html'],
    comment: 'Browse the web safely',
    macosLaunchBlocked: false,
    macosLaunchNote: null,
  },
  {
    id: 'signal.desktop',
    name: 'Signal',
    command: 'signal-desktop',
    args: [],
    icon: null,
    terminal: false,
    desktopFile: '/usr/share/applications/signal.desktop',
    categories: ['Network', 'Chat'],
    keywords: ['chat', 'messaging'],
    mimeTypes: [],
    comment: 'Private messaging app',
    macosLaunchBlocked: false,
    macosLaunchNote: null,
  },
];

const envResult = {
  version: '0.10.1',
  dependencies: { errors: [], warnings: [] },
  hostEnvironment: {
    platform: 'linux',
    linux: {
      displayServer: 'wayland',
      waylandSocket: '/run/user/1000/wayland-0',
      audioDaemon: 'pipewire',
      pipewireSocket: '/run/user/1000/pipewire-0',
      dbusSessionSocket: '/run/user/1000/bus',
      hasDri: true,
      gpuDevices: ['/dev/dri/renderD128'],
      videoDevices: ['/dev/video0'],
      usernsRestricted: false,
    },
  },
  resolvedCapabilities: {
    warnings: [],
    envPassthrough: ['WAYLAND_DISPLAY', 'XDG_RUNTIME_DIR', 'DBUS_SESSION_BUS_ADDRESS'],
  },
};

const { test, expect } = createTauriTest({
  devUrl: 'http://localhost:1420',
  tauriCommand: 'pnpm dev',
  tauriFeatures: ['e2e-testing'],
  startTimeout: 60,
  ipcContext: {
    SS_APP_VERSION: APP_VERSION,
    SS_PROFILES: profiles,
    SS_CATEGORIES: categories,
    SS_SESSIONS: sessions,
    SS_ACTIVITY: activity,
    SS_CUSTOM_PRESETS: customPresets,
    SS_APPS: installedApps,
    SS_ENV: envResult,
    SS_BASELINES: {
      'local-coding': localCodingBaseline,
      'strict-local': strictLocalBaseline,
      'cloud-agent': localCodingBaseline,
      'safe-browsing': safeBrowsingBaseline,
      'offline-browsing': offlineBrowsingBaseline,
      'meetings-ready': meetingsBaseline,
      'text-only': safeBrowsingBaseline,
      recording: meetingsBaseline,
    },
  },
  ipcMocks: {
    get_app_settings: () => ({
      start_on_login: true,
      start_hidden: false,
      close_to_tray: true,
      per_app_tray_icons: true,
      scale: 1,
      theme_mode: 'dark',
      background_animation: 'static',
      update_checks: true,
    }),
    get_system_theme: () => ({
      colorScheme: 'dark',
      accentColor: null,
      source: 'browser-fallback',
      palette: null,
    }),
    check_env: () => SS_ENV,
    list_categories: () => SS_CATEGORIES,
    list_profiles: () => ({ profiles: SS_PROFILES, warnings: [] }),
    list_sessions: () => SS_SESSIONS,
    list_activity: (args) =>
      args?.profileId === 'claude-code' ? SS_ACTIVITY : [],
    get_preset_baseline: (args) => SS_BASELINES[args?.presetId] ?? SS_BASELINES['local-coding'],
    list_custom_presets: () => SS_CUSTOM_PRESETS,
    discover_installed_apps: () => SS_APPS,
    autocomplete_command: () => ['claude', 'firefox', 'signal-desktop'],
    lookup_catalog_app: (args) => {
      const q = args?.query ?? {};
      const key = `${q.desktopId ?? ''} ${q.binary ?? ''}`.toLowerCase();
      if (key.includes('claude')) {
        return {
          id: 'claude-code',
          name: 'Claude Code',
          category: 'ai-agent',
          appType: 'tui',
          tier: 'curated',
          defaults: {
            extraAllowWrite: ['~/Projects'],
            extraAllowedDomains: ['api.anthropic.com:443'],
            ownDataDirs: ['~/.claude'],
          },
          presets: {
            'local-coding': { summary: 'Project folder writable, SSH/cloud keys hidden.' },
          },
        };
      }
      if (key.includes('firefox')) {
        return {
          id: 'firefox',
          name: 'Firefox',
          category: 'web-browser',
          appType: 'gui',
          tier: 'curated',
          defaults: {
            extraAllowWrite: ['~/Downloads'],
            extraAllowedDomains: [],
            ownDataDirs: ['~/.mozilla'],
          },
          presets: {
            'safe-browsing': { summary: 'Web access and Downloads folder; personal folders blocked.' },
          },
        };
      }
      return null;
    },
    inference_probe_server: (args) =>
      Number(args?.port) === 11434
        ? { reachable: true, detail: 'HTTP 200 · Ollama detected' }
        : { reachable: false, detail: 'Connection refused' },
    inference_scan_ports: () => [{ port: 11434, reachable: true }],
    inference_is_server_installed: (args) => args?.serverId === 'lmstudio',
    check_launch_conflicts: () => [],
    get_update_state: () => ({
      status: 'up_to_date',
      current: SS_APP_VERSION,
      latest: SS_APP_VERSION,
      selfUpdate: false,
      htmlUrl: 'https://github.com/bramvanoploo/sandbox-it/releases',
      error: null,
      dismissed: false,
    }),
    get_post_update_state: () => ({
      needsOverlay: false,
      version: SS_APP_VERSION,
      notes: '',
      htmlUrl: 'https://github.com/bramvanoploo/sandbox-it/releases',
    }),
    set_app_settings: () => undefined,
    'plugin:webview|set_webview_zoom': () => null,
  },
});

async function applyTheme(page: import('@playwright/test').Page, scheme: 'dark' | 'light') {
  await page.evaluate((mode) => {
    const isDark = mode === 'dark';
    document.documentElement.classList.toggle('dark', isDark);
    document.documentElement.style.colorScheme = mode;
    localStorage.setItem(
      'sandbox-it-theme-bootstrap',
      JSON.stringify({
        dark: isDark,
        bg: isDark ? '#0b0e12' : '#f4f4f5',
        fg: isDark ? '#f4f4f5' : '#18181b',
        primary: isDark ? '#3b82f6' : '#2563eb',
      }),
    );
  }, scheme);
  await page.waitForTimeout(250);
}

for (const scheme of ['dark', 'light'] as const) {
  test(`capture ${scheme} screenshots`, async ({ tauriPage, page }) => {
    const dir = resolve(OUT_ROOT, scheme);
    await expect(tauriPage.getByText('Claude Code').first()).toBeVisible();
    await applyTheme(page, scheme);

    // 1. Hero overview (Claude Code live protected session)
    await page.screenshot({ path: resolve(dir, 'hero-overview.png') });

    // 2. Claude Code tabs: Files, Network, Credentials, Activity, Launch
    await tauriPage.getByRole('button', { name: 'Files & folders' }).click();
    await page.waitForTimeout(180);
    await page.screenshot({ path: resolve(dir, 'tab-files.png') });

    await tauriPage.getByRole('button', { name: 'Network' }).click();
    await page.waitForTimeout(350);
    await page.screenshot({ path: resolve(dir, 'tab-network.png') });

    await tauriPage.getByRole('button', { name: 'Credentials' }).click();
    await page.waitForTimeout(180);
    await page.screenshot({ path: resolve(dir, 'tab-credentials.png') });

    await tauriPage.getByRole('button', { name: /Activity/ }).first().click();
    await page.waitForTimeout(200);
    await page.screenshot({ path: resolve(dir, 'tab-activity.png') });

    await tauriPage.locator('nav[aria-label="Application sections"]').getByRole('button', { name: 'Launch' }).click();
    await page.waitForTimeout(180);
    await page.screenshot({ path: resolve(dir, 'tab-launch.png') });

    // 3. Google Chrome Overview & Hardware tabs
    await tauriPage.getByRole('button', { name: /Google Chrome/ }).click();
    await page.waitForTimeout(200);
    await page.screenshot({ path: resolve(dir, 'tab-overview.png') });

    await tauriPage.getByRole('button', { name: 'Hardware & devices' }).click();
    await page.waitForTimeout(180);
    await page.screenshot({ path: resolve(dir, 'tab-hardware.png') });

    // 4. Diagnostics view
    await tauriPage.getByRole('button', { name: /System & Diagnostics/ }).click();
    await page.waitForTimeout(250);
    await page.screenshot({ path: resolve(dir, 'diagnostics.png') });

    // 5. Add App Wizard — catalog hit (Protection step) & AI Inference step
    await tauriPage.getByRole('button', { name: 'Add', exact: true }).click();
    await page.waitForTimeout(250);
    await tauriPage.getByText('Claude Code', { exact: true }).last().click();
    await page.waitForTimeout(250);
    await tauriPage.getByRole('button', { name: /Next|Continue/i }).click();
    await page.waitForTimeout(300);
    await page.screenshot({ path: resolve(dir, 'wizard-catalog.png') });

    await tauriPage.getByRole('button', { name: /Next|Continue/i }).click();
    await page.waitForTimeout(350);
    await tauriPage.getByRole('button', { name: 'Add', exact: true }).last().click();
    await page.waitForTimeout(200);
    await tauriPage.locator('form button[type="submit"]').click();
    await page.waitForTimeout(450);
    await page.screenshot({ path: resolve(dir, 'wizard-inference.png') });
  });
}
