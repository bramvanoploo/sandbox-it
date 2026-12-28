import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { dismissWebsiteSplash, SPLASH_DISPLAY_MS } from './splash';

function createMockEnv(reducedMotion: boolean) {
  const classes = new Set<string>();
  const listeners = new Map<string, Set<() => void>>();
  let removed = false;

  const el = {
    classList: {
      add: (c: string) => classes.add(c),
      contains: (c: string) => classes.has(c),
    },
    addEventListener: (ev: string, fn: () => void) => {
      const set = listeners.get(ev) ?? new Set();
      set.add(fn);
      listeners.set(ev, set);
    },
    removeEventListener: (ev: string, fn: () => void) => {
      listeners.get(ev)?.delete(fn);
    },
    remove: () => {
      removed = true;
    },
    emit: (ev: string) => {
      for (const fn of [...(listeners.get(ev) ?? [])]) fn();
    },
  };

  const winListeners = new Map<string, Set<() => void>>();
  const mockWin = {
    __SANDBOX_IT_SPLASH_START__: performance.now(),
    __SANDBOX_IT_STOP_SPLASH_BG__: vi.fn(),
    matchMedia: () => ({ matches: reducedMotion }),
    addEventListener: (ev: string, fn: () => void) => {
      const set = winListeners.get(ev) ?? new Set();
      set.add(fn);
      winListeners.set(ev, set);
    },
    removeEventListener: (ev: string, fn: () => void) => {
      winListeners.get(ev)?.delete(fn);
    },
    setTimeout: globalThis.setTimeout.bind(globalThis),
    clearTimeout: globalThis.clearTimeout.bind(globalThis),
  };

  const mockDoc = {
    getElementById: (id: string) => (id === 'app-splash' && !removed ? el : null),
  };

  vi.stubGlobal('window', mockWin);
  vi.stubGlobal('document', mockDoc);

  return {
    el,
    mockWin,
    classes,
    isRemoved: () => removed,
  };
}

describe('dismissWebsiteSplash', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it('keeps splash visible for the full 4 seconds before fading out and removing', () => {
    const env = createMockEnv(false);
    const onDone = vi.fn();

    dismissWebsiteSplash(onDone);

    vi.advanceTimersByTime(SPLASH_DISPLAY_MS - 100);
    expect(env.isRemoved()).toBe(false);
    expect(env.classes.has('splash-leaving')).toBe(false);
    expect(onDone).not.toHaveBeenCalled();

    vi.advanceTimersByTime(100);
    expect(env.classes.has('splash-leaving')).toBe(true);
    expect(env.isRemoved()).toBe(false);

    vi.advanceTimersByTime(350);
    expect(env.isRemoved()).toBe(true);
    expect(onDone).toHaveBeenCalledOnce();
  });

  it('skips immediately when clicked before 4 seconds', () => {
    const env = createMockEnv(false);
    const onDone = vi.fn();

    dismissWebsiteSplash(onDone);
    vi.advanceTimersByTime(500);
    expect(env.isRemoved()).toBe(false);

    env.el.emit('click');
    expect(env.classes.has('splash-leaving')).toBe(true);

    vi.advanceTimersByTime(350);
    expect(env.isRemoved()).toBe(true);
    expect(onDone).toHaveBeenCalledOnce();
  });

  it('stays visible for 4 seconds under prefers-reduced-motion then removes without fade', () => {
    const env = createMockEnv(true);
    const onDone = vi.fn();

    dismissWebsiteSplash(onDone);

    vi.advanceTimersByTime(SPLASH_DISPLAY_MS - 100);
    expect(env.isRemoved()).toBe(false);
    expect(onDone).not.toHaveBeenCalled();

    vi.advanceTimersByTime(100);
    expect(env.classes.has('splash-leaving')).toBe(false);
    expect(env.isRemoved()).toBe(true);
    expect(onDone).toHaveBeenCalledOnce();
  });
});
