import { describe, expect, it, vi } from 'vitest';
import { settingsStore } from './settings.svelte';

const storage = new Map<string, string>();
vi.stubGlobal('window', {
  localStorage: {
    getItem: (key: string) => storage.get(key) ?? null,
    setItem: (key: string, value: string) => void storage.set(key, value),
  },
});

let currentWebview: () => { setZoom: (scale: number) => Promise<void> };
vi.mock('@tauri-apps/api/webview', () => ({
  getCurrentWebview: () => currentWebview(),
}));

let invokeImpl: (cmd: string, args?: Record<string, unknown>) => Promise<unknown>;
vi.mock('@tauri-apps/api/core', () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => invokeImpl(cmd, args),
}));

describe('settingsStore', () => {
  it('scales, persists, and applies native zoom', async () => {
    const zoomCalls: number[] = [];
    currentWebview = () => ({
      setZoom: async (scale: number) => {
        zoomCalls.push(scale);
      },
    });

    settingsStore.setScale(1.25);

    expect(settingsStore.scale).toBe(1.25);
    expect(storage.get('sandbox-it.ui-scale')).toBe('1.25');
    expect(zoomCalls).toContain(1.25);
  });

  it('clamps out-of-range input', async () => {
    currentWebview = () => ({ setZoom: async () => {} });

    settingsStore.setScale(2);

    expect(settingsStore.scale).toBe(1.5);
  });

  it('does not throw when the webview API is unavailable (browser dev)', async () => {
    currentWebview = () => {
      throw new TypeError('window.__TAURI_INTERNALS__ is undefined');
    };

    expect(() => settingsStore.setScale(1.1)).not.toThrow();
    expect(settingsStore.scale).toBe(1.1);
  });

  it('swallows zoom permission failures', async () => {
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
  it('init() loads app settings', async () => {
    currentWebview = () => ({ setZoom: async () => {} });
    invokeImpl = async (cmd) => {
      if (cmd === 'get_app_settings') {
        return { start_on_login: true, start_hidden: false, close_to_tray: true };
      }
      throw new Error(`unexpected command ${cmd}`);
    };

    await settingsStore.init();

    expect(settingsStore.appSettings.start_on_login).toBe(true);
    expect(settingsStore.appSettings.close_to_tray).toBe(true);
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
      settings: { start_on_login: true, start_hidden: true, close_to_tray: true },
    });
  });

  it('reverts when set_app_settings fails', async () => {
    const before = { ...settingsStore.appSettings };
    invokeImpl = async () => {
      throw new Error('invoke failed');
    };

    await settingsStore.setAppSetting('start_hidden', false);

    expect(settingsStore.appSettings).toEqual(before);
  });
});