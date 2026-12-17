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