const SPLASH_ID = 'app-splash';
const LEAVING_CLASS = 'splash-leaving';
const FALLBACK_REMOVE_MS = 250;
export const MIN_SPLASH_DISPLAY_MS = 4000;

interface SplashWindow extends Window {
  __SANDBOX_IT_STOP_SPLASH_BG__?: () => void;
  __SANDBOX_IT_SPLASH_START__?: number;
  __SANDBOX_IT_SPLASH_MODE__?: 'worker' | 'main';
}

function getNow(): number {
  return typeof performance !== 'undefined' ? performance.now() : Date.now();
}

function stopSplashBackground(): void {
  if (typeof window === 'undefined') return;
  const win = window as SplashWindow;
  if (typeof win.__SANDBOX_IT_STOP_SPLASH_BG__ === 'function') {
    win.__SANDBOX_IT_STOP_SPLASH_BG__();
  }
  delete win.__SANDBOX_IT_STOP_SPLASH_BG__;
  delete win.__SANDBOX_IT_SPLASH_START__;
  delete win.__SANDBOX_IT_SPLASH_MODE__;
}

function startFadeOut(el: Element): void {
  if (el.classList.contains(LEAVING_CLASS)) return;

  let removed = false;
  const finish = () => {
    if (removed) return;
    removed = true;
    clearTimeout(timer);
    el.removeEventListener('transitionend', finish);
    stopSplashBackground();
    el.remove();
  };

  el.classList.add(LEAVING_CLASS);
  el.addEventListener('transitionend', finish, { once: true });
  const timer = setTimeout(finish, FALLBACK_REMOVE_MS);
}

/**
 * Fade out and remove the pre-mount `#app-splash` overlay once initial data
 * is ready, enforcing a minimum display time (`MIN_SPLASH_DISPLAY_MS = 4000`).
 * Safe to call repeatedly or when no splash element exists.
 */
export function dismissAppSplash(
  doc: Document = document,
  minDisplayMs: number = MIN_SPLASH_DISPLAY_MS,
): void {
  const el = doc.getElementById(SPLASH_ID);
  if (!el || el.classList.contains(LEAVING_CLASS)) return;

  const reducedMotion =
    typeof window !== 'undefined' &&
    typeof window.matchMedia === 'function' &&
    window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  if (reducedMotion) {
    stopSplashBackground();
    el.remove();
    return;
  }

  const startedAt =
    typeof window !== 'undefined' ? (window as SplashWindow).__SANDBOX_IT_SPLASH_START__ : undefined;
  const elapsed = typeof startedAt === 'number' ? Math.max(0, getNow() - startedAt) : minDisplayMs;
  const remaining = Math.max(0, minDisplayMs - elapsed);

  if (remaining === 0) {
    startFadeOut(el);
    return;
  }

  setTimeout(() => {
    if (!el.classList.contains(LEAVING_CLASS)) {
      startFadeOut(el);
    }
  }, remaining);
}
