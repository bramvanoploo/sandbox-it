import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  readStoredPreference,
  resolveScheme,
  THEME_STORAGE_KEY,
  writeStoredPreference,
} from './theme.svelte';

describe('theme', () => {
  const originalLocalStorage = globalThis.localStorage;

  afterEach(() => {
    vi.restoreAllMocks();
    Object.defineProperty(globalThis, 'localStorage', {
      value: originalLocalStorage,
      configurable: true,
    });
  });

  it('resolves explicit light/dark preferences and falls back to OS preference', () => {
    expect(resolveScheme('dark', false)).toBe('dark');
    expect(resolveScheme('light', true)).toBe('light');
    expect(resolveScheme('system', true)).toBe('dark');
    expect(resolveScheme('system', false)).toBe('light');
  });

  it('reads and writes stored preferences safely even when localStorage throws', () => {
    const store = new Map<string, string>();
    Object.defineProperty(globalThis, 'localStorage', {
      configurable: true,
      value: {
        getItem: (k: string) => store.get(k) ?? null,
        setItem: (k: string, v: string) => void store.set(k, v),
        removeItem: (k: string) => void store.delete(k),
      },
    });

    writeStoredPreference('dark');
    expect(store.get(THEME_STORAGE_KEY)).toBe('dark');
    expect(readStoredPreference()).toBe('dark');

    store.set(THEME_STORAGE_KEY, 'corrupt-value');
    expect(readStoredPreference()).toBe('system');

    Object.defineProperty(globalThis, 'localStorage', {
      configurable: true,
      value: {
        getItem: () => {
          throw new Error('blocked');
        },
        setItem: () => {
          throw new Error('blocked');
        },
        removeItem: () => {
          throw new Error('blocked');
        },
      },
    });

    expect(() => writeStoredPreference('light')).not.toThrow();
    expect(readStoredPreference()).toBe('system');
  });
});
