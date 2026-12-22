import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { dismissAppSplash, MIN_SPLASH_DISPLAY_MS } from './brand-splash';

class FakeSplashElement {
  removed = false;
  classes = new Set<string>();
  listeners = new Map<string, Array<() => void>>();

  classList = {
    contains: (cls: string) => this.classes.has(cls),
    add: (cls: string) => {
      this.classes.add(cls);
    },
  };

  addEventListener(type: string, cb: () => void) {
    const arr = this.listeners.get(type) ?? [];
    arr.push(cb);
    this.listeners.set(type, arr);
  }

  removeEventListener(type: string, cb: () => void) {
    const arr = this.listeners.get(type) ?? [];
    this.listeners.set(
      type,
      arr.filter((fn) => fn !== cb),
    );
  }

  emit(type: string) {
    for (const cb of [...(this.listeners.get(type) ?? [])]) {
      cb();
    }
  }

  remove() {
    this.removed = true;
  }
}

describe('dismissAppSplash', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it('adds splash-leaving, stops wave-grid bg, and removes on transitionend', () => {
    const stopBg = vi.fn();
    const win = { __SANDBOX_IT_STOP_SPLASH_BG__: stopBg };
    vi.stubGlobal('window', win);

    const el = new FakeSplashElement();
    const doc = { getElementById: () => el } as unknown as Document;

    dismissAppSplash(doc, 0);
    expect(el.classList.contains('splash-leaving')).toBe(true);
    expect(el.removed).toBe(false);
    expect(stopBg).not.toHaveBeenCalled();

    // Calling twice is idempotent
    dismissAppSplash(doc, 0);
    expect(el.listeners.get('transitionend')).toHaveLength(1);

    el.emit('transitionend');
    expect(stopBg).toHaveBeenCalledTimes(1);
    expect(win.__SANDBOX_IT_STOP_SPLASH_BG__).toBeUndefined();
    expect(el.removed).toBe(true);
  });

  it('waits until MIN_SPLASH_DISPLAY_MS (5000ms) has elapsed before fading out', () => {
    const stopBg = vi.fn();
    const start = performance.now();
    const win = {
      __SANDBOX_IT_STOP_SPLASH_BG__: stopBg,
      __SANDBOX_IT_SPLASH_START__: start,
    };
    vi.stubGlobal('window', win);

    const el = new FakeSplashElement();
    const doc = { getElementById: () => el } as unknown as Document;

    expect(MIN_SPLASH_DISPLAY_MS).toBe(5000);
    dismissAppSplash(doc);
    expect(el.classList.contains('splash-leaving')).toBe(false);

    vi.advanceTimersByTime(4999);
    expect(el.classList.contains('splash-leaving')).toBe(false);

    vi.advanceTimersByTime(1);
    expect(el.classList.contains('splash-leaving')).toBe(true);

    el.emit('transitionend');
    expect(stopBg).toHaveBeenCalledTimes(1);
    expect(el.removed).toBe(true);
  });

  it('stops wave-grid bg and removes via fallback timer when transitionend does not fire', () => {
    const stopBg = vi.fn();
    const win = { __SANDBOX_IT_STOP_SPLASH_BG__: stopBg };
    vi.stubGlobal('window', win);

    const el = new FakeSplashElement();
    const doc = { getElementById: () => el } as unknown as Document;

    dismissAppSplash(doc, 0);
    expect(el.removed).toBe(false);

    vi.advanceTimersByTime(199);
    expect(el.removed).toBe(false);
    expect(stopBg).not.toHaveBeenCalled();

    vi.advanceTimersByTime(51);
    expect(stopBg).toHaveBeenCalledTimes(1);
    expect(win.__SANDBOX_IT_STOP_SPLASH_BG__).toBeUndefined();
    expect(el.removed).toBe(true);
  });

  it('stops wave-grid bg and removes immediately when prefers-reduced-motion is enabled', () => {
    const stopBg = vi.fn();
    const win = {
      matchMedia: () => ({ matches: true }),
      __SANDBOX_IT_STOP_SPLASH_BG__: stopBg,
    };
    vi.stubGlobal('window', win);

    const el = new FakeSplashElement();
    const doc = { getElementById: () => el } as unknown as Document;

    dismissAppSplash(doc);
    expect(stopBg).toHaveBeenCalledTimes(1);
    expect(win.__SANDBOX_IT_STOP_SPLASH_BG__).toBeUndefined();
    expect(el.removed).toBe(true);
  });

  it('is a no-op when splash element is absent', () => {
    const doc = { getElementById: () => null } as unknown as Document;
    expect(() => dismissAppSplash(doc)).not.toThrow();
  });

  it('invokes onDone across transitionend, fallback timer, reduced-motion, and missing splash', () => {
    // Missing element
    const missingDone = vi.fn();
    dismissAppSplash({ getElementById: () => null } as unknown as Document, 0, missingDone);
    expect(missingDone).toHaveBeenCalledTimes(1);

    // transitionend
    const transitionDone = vi.fn();
    vi.stubGlobal('window', { __SANDBOX_IT_STOP_SPLASH_BG__: vi.fn() });
    const el1 = new FakeSplashElement();
    dismissAppSplash({ getElementById: () => el1 } as unknown as Document, 0, transitionDone);
    expect(transitionDone).not.toHaveBeenCalled();
    el1.emit('transitionend');
    expect(transitionDone).toHaveBeenCalledTimes(1);

    // Fallback timer
    const fallbackDone = vi.fn();
    const el2 = new FakeSplashElement();
    dismissAppSplash({ getElementById: () => el2 } as unknown as Document, 0, fallbackDone);
    vi.advanceTimersByTime(250);
    expect(fallbackDone).toHaveBeenCalledTimes(1);

    // prefers-reduced-motion
    const reducedDone = vi.fn();
    vi.stubGlobal('window', {
      matchMedia: () => ({ matches: true }),
      __SANDBOX_IT_STOP_SPLASH_BG__: vi.fn(),
    });
    const el3 = new FakeSplashElement();
    dismissAppSplash({ getElementById: () => el3 } as unknown as Document, 0, reducedDone);
    expect(reducedDone).toHaveBeenCalledTimes(1);
  });
});
