import { beforeEach, describe, expect, it, vi } from 'vitest';
import { themeStore } from './theme.svelte';
import { settingsStore } from './settings.svelte';
import { DEFAULT_APP_SETTINGS } from './settings';
import type { SystemTheme, ThemePalette } from './types/sandbox';

function systemTheme(overrides: Partial<SystemTheme> = {}): SystemTheme {
  return {
    colorScheme: 'light',
    accentColor: null,
    source: 'test',
    palette: null,
    ...overrides,
  };
}

function palette(background: string | null): ThemePalette {
  return { background, foreground: null, card: null, border: null, muted: null };
}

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

describe('themeStore.initialBackground', () => {
  beforeEach(() => {
    settingsStore.appSettings = { ...DEFAULT_APP_SETTINGS };
    themeStore.systemTheme = null;
  });

  it('falls back to the light default without a system theme', () => {
    expect(themeStore.initialBackground()).toBe('#f4f4f5');
  });

  it('uses the fixed defaults for manual modes', () => {
    settingsStore.appSettings = { ...DEFAULT_APP_SETTINGS, theme_mode: 'dark' };
    expect(themeStore.initialBackground()).toBe('#0b0e12');
    settingsStore.appSettings = { ...DEFAULT_APP_SETTINGS, theme_mode: 'light' };
    expect(themeStore.initialBackground()).toBe('#f4f4f5');
  });

  it('uses the palette background for system-full', () => {
    themeStore.systemTheme = systemTheme({ palette: palette('#1a1b26') });
    expect(themeStore.initialBackground()).toBe('#1a1b26');
    themeStore.systemTheme = systemTheme({ palette: palette('#fafafa') });
    expect(themeStore.initialBackground()).toBe('#fafafa');
  });

  it('falls back to the scheme for system-accent', () => {
    themeStore.systemTheme = systemTheme({ colorScheme: 'dark', accentColor: '#3b82f6' });
    expect(themeStore.initialBackground()).toBe('#0b0e12');
  });
});

describe('themeStore bootstrap colors', () => {
  beforeEach(() => {
    settingsStore.appSettings = { ...DEFAULT_APP_SETTINGS };
    themeStore.systemTheme = null;
  });

  it('returns foreground and primary defaults for manual modes', () => {
    settingsStore.appSettings = { ...DEFAULT_APP_SETTINGS, theme_mode: 'dark' };
    expect(themeStore.initialForeground()).toBe('#f4f4f5');
    expect(themeStore.initialPrimary()).toBe('#3b82f6');

    settingsStore.appSettings = { ...DEFAULT_APP_SETTINGS, theme_mode: 'light' };
    expect(themeStore.initialForeground()).toBe('#18181b');
    expect(themeStore.initialPrimary()).toBe('#2563eb');
  });

  it('uses system accent and foreground in system-full mode', () => {
    settingsStore.appSettings = { ...DEFAULT_APP_SETTINGS, theme_mode: 'system-full' };
    themeStore.systemTheme = systemTheme({
      colorScheme: 'dark',
      accentColor: '#88c0d0',
      palette: {
        background: '#2e3440',
        foreground: '#eceff4',
        card: null,
        border: null,
        muted: null,
      },
    });
    expect(themeStore.initialForeground()).toBe('#eceff4');
    expect(themeStore.initialPrimary()).toBe('#88c0d0');
  });
});
