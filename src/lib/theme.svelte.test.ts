import { beforeEach, describe, expect, it, vi } from 'vitest';
import { themeStore } from './theme.svelte';
import { settingsStore } from './settings.svelte';
import { DEFAULT_APP_SETTINGS } from './settings';

let invokeImpl: (cmd: string, args?: Record<string, unknown>) => Promise<unknown> = async (cmd) => {
  if (cmd === 'set_app_settings') return undefined;
  throw new Error(`unexpected command ${cmd}`);
};
vi.mock('@tauri-apps/api/core', () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => invokeImpl(cmd, args),
}));

describe('themeStore mode', () => {
  beforeEach(() => {
    settingsStore.appSettings = { ...DEFAULT_APP_SETTINGS };
  });

  it('persists the mode through settings and reflects it', () => {
    const calls: Array<{ cmd: string; args?: Record<string, unknown> }> = [];
    invokeImpl = async (cmd, args) => {
      calls.push({ cmd, args });
      if (cmd === 'set_app_settings') return undefined;
      throw new Error(`unexpected command ${cmd}`);
    };

    themeStore.setMode('dark');

    expect(themeStore.mode).toBe('dark');
    expect(settingsStore.appSettings.theme_mode).toBe('dark');
    const call = calls.find((c) => c.cmd === 'set_app_settings');
    expect(call?.args).toEqual({
      settings: { ...DEFAULT_APP_SETTINGS, theme_mode: 'dark' },
    });
  });

  it('reflects a mode loaded from settings', () => {
    settingsStore.appSettings = { ...DEFAULT_APP_SETTINGS, theme_mode: 'light' };
    expect(themeStore.mode).toBe('light');
  });
});
