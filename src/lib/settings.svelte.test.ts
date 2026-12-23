import { beforeEach, describe, expect, it, vi } from 'vitest';
import { settingsStore } from './settings.svelte';
import { DEFAULT_APP_SETTINGS } from './settings';

let currentWebview: () => { setZoom: (scale: number) => Promise<void> };
vi.mock('@tauri-apps/api/webview', () => ({
  getCurrentWebview: () => currentWebview(),
}));

let invokeImpl: (cmd: string, args?: Record<string, unknown>) => Promise<unknown> = async (cmd) => {
  if (cmd === 'get_app_settings') return { ...DEFAULT_APP_SETTINGS };
  if (cmd === 'set_app_settings') return undefined;
  throw new Error(`unexpected command ${cmd}`);
};
vi.mock('@tauri-apps/api/core', () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => invokeImpl(cmd, args),
}));

describe('settingsStore scale', () => {
  beforeEach(() => {
    settingsStore.appSettings = { ...DEFAULT_APP_SETTINGS };
    currentWebview = () => ({ setZoom: async () => {} });
  });

  it('persists scale through set_app_settings and applies native zoom', () => {
    const zoomCalls: number[] = [];
    const calls: Array<{ cmd: string; args?: Record<string, unknown> }> = [];
    currentWebview = () => ({
      setZoom: async (scale: number) => {
        zoomCalls.push(scale);
      },
    });
    invokeImpl = async (cmd, args) => {
      calls.push({ cmd, args });
      if (cmd === 'set_app_settings') return undefined;
      throw new Error(`unexpected command ${cmd}`);
    };

    settingsStore.setScale(1.25);

    expect(settingsStore.scale).toBe(1.25);
    expect(zoomCalls).toContain(1.25);
    const call = calls.find((c) => c.cmd === 'set_app_settings');
    expect(call?.args).toEqual({
      settings: { ...DEFAULT_APP_SETTINGS, scale: 1.25 },
    });
  });

  it('clamps out-of-range input', () => {
    settingsStore.setScale(2);
    expect(settingsStore.scale).toBe(1.5);
  });

  it('previewing scale updates zoom without persisting', () => {
    const zoomCalls: number[] = [];
    currentWebview = () => ({
      setZoom: async (scale: number) => {
        zoomCalls.push(scale);
      },
    });
    invokeImpl = async (cmd) => {
      throw new Error(`unexpected command ${cmd}`);
    };

    settingsStore.setScale(1.1, false);

    expect(settingsStore.scale).toBe(1.1);
    expect(zoomCalls).toContain(1.1);
  });

  it('does not throw when the webview API is unavailable (browser dev)', () => {
    currentWebview = () => {
      throw new TypeError('window.__TAURI_INTERNALS__ is undefined');
    };

    expect(() => settingsStore.setScale(1.1)).not.toThrow();
    expect(settingsStore.scale).toBe(1.1);
  });

  it('swallows zoom permission failures', () => {
    currentWebview = () => ({
      setZoom: async () => {
        throw new Error('core:webview:allow-set-webview-zoom not granted');
      },
    });

    expect(() => settingsStore.setScale(0.9)).not.toThrow();
    expect(settingsStore.scale).toBe(0.9);
  });
});

describe('app settings', () => {
  beforeEach(() => {
    settingsStore.appSettings = { ...DEFAULT_APP_SETTINGS };
    currentWebview = () => ({ setZoom: async () => {} });
  });

  it('init() loads app settings', async () => {
    invokeImpl = async (cmd) => {
      if (cmd === 'get_app_settings') {
        return {
          start_on_login: true,
          start_hidden: false,
          close_to_tray: true,
          per_app_tray_icons: true,
          scale: 1.5,
          theme_mode: 'light',
          background_animation: 'static',
        };
      }
      throw new Error(`unexpected command ${cmd}`);
    };

    await settingsStore.init();

    expect(settingsStore.appSettings).toEqual({
      start_on_login: true,
      start_hidden: false,
      close_to_tray: true,
      per_app_tray_icons: true,
      scale: 1.5,
      theme_mode: 'light',
      background_animation: 'static',
      update_checks: true,
      dismissed_update_version: '',
      notes_seen_version: '',
    });
  });

  it('setAppSetting updates optimistically and persists the full object', async () => {
    const calls: Array<{ cmd: string; args?: Record<string, unknown> }> = [];
    invokeImpl = async (cmd, args) => {
      calls.push({ cmd, args });
      if (cmd === 'set_app_settings') return undefined;
      throw new Error(`unexpected command ${cmd}`);
    };

    await settingsStore.setAppSetting('start_hidden', true);

    expect(settingsStore.appSettings.start_hidden).toBe(true);
    const call = calls.find((c) => c.cmd === 'set_app_settings');
    expect(call?.args).toEqual({
      settings: {
        start_on_login: false,
        start_hidden: true,
        close_to_tray: false,
        per_app_tray_icons: false,
        scale: 1,
        theme_mode: 'system-full',
        background_animation: 'static',
        update_checks: true,
        dismissed_update_version: '',
        notes_seen_version: '',
      },
    });
  });

  it('setAppSetting persists per_app_tray_icons in the full object', async () => {
    const calls: Array<{ cmd: string; args?: Record<string, unknown> }> = [];
    invokeImpl = async (cmd, args) => {
      calls.push({ cmd, args });
      if (cmd === 'set_app_settings') return undefined;
      throw new Error(`unexpected command ${cmd}`);
    };

    await settingsStore.setAppSetting('per_app_tray_icons', true);

    expect(settingsStore.appSettings.per_app_tray_icons).toBe(true);
    const call = calls.find((c) => c.cmd === 'set_app_settings');
    expect((call?.args as { settings: Record<string, unknown> }).settings.per_app_tray_icons).toBe(
      true,
    );
  });

  it('reverts when set_app_settings fails', async () => {
    invokeImpl = async () => {
      throw new Error('invoke failed');
    };

    await settingsStore.setAppSetting('start_hidden', true);

    expect(settingsStore.appSettings).toEqual(DEFAULT_APP_SETTINGS);
  });

  it('reverts string values (theme mode) when persistence fails', async () => {
    invokeImpl = async () => {
      throw new Error('invoke failed');
    };

    await settingsStore.setAppSetting('theme_mode', 'dark');

    expect(settingsStore.appSettings).toEqual(DEFAULT_APP_SETTINGS);
  });

  it('setAppSetting persists background_animation and reverts on failure', async () => {
    const calls: Array<{ cmd: string; args?: Record<string, unknown> }> = [];
    invokeImpl = async (cmd, args) => {
      calls.push({ cmd, args });
      if (cmd === 'set_app_settings') return undefined;
      throw new Error(`unexpected command ${cmd}`);
    };

    await settingsStore.setAppSetting('background_animation', 'animated');
    expect(settingsStore.appSettings.background_animation).toBe('animated');
    const call = calls.find((c) => c.cmd === 'set_app_settings');
    expect(
      (call?.args as { settings: Record<string, unknown> }).settings.background_animation,
    ).toBe('animated');

    invokeImpl = async () => {
      throw new Error('invoke failed');
    };
    await settingsStore.setAppSetting('background_animation', 'off');
    expect(settingsStore.appSettings.background_animation).toBe('animated');
  });

  it('reverts only the failed key when a concurrent call persists another', async () => {
    let firstCall = true;
    invokeImpl = async () => {
      if (firstCall) {
        firstCall = false;
        throw new Error('invoke failed');
      }
      return undefined;
    };

    const failed = settingsStore.setAppSetting('start_hidden', true);
    const persisted = settingsStore.setAppSetting('scale', 1.25);
    await Promise.all([failed, persisted]);

    expect(settingsStore.appSettings.start_hidden).toBe(false);
    expect(settingsStore.appSettings.scale).toBe(1.25);
  });
});