const SPLASH_ID = 'app-splash';
const LEAVING_CLASS = 'splash-leaving';
const FALLBACK_REMOVE_MS = 320;
export const SPLASH_DISPLAY_MS = 4000;

interface SplashWindow extends Window {
  __SANDBOX_IT_STOP_SPLASH_BG__?: () => void;
  __SANDBOX_IT_SPLASH_START__?: number;
}

function nowMs(): number {
  return typeof performance !== 'undefined' ? performance.now() : Date.now();
}

function stopSplashBackground(): void {
  if (typeof window === 'undefined') return;
  const win = window as SplashWindow;
  if (typeof win.__SANDBOX_IT_STOP_SPLASH_BG__ === 'function') {
    try {
      win.__SANDBOX_IT_STOP_SPLASH_BG__();
    } catch {
      // Never block splash dismissal on worker/canvas cleanup errors.
    }
  }
  delete win.__SANDBOX_IT_STOP_SPLASH_BG__;
  delete win.__SANDBOX_IT_SPLASH_START__;
}

/**
 * Dismiss `#app-splash` after `SPLASH_DISPLAY_MS` (4 seconds) from splash start,
 * allowing click or Escape/Enter/Space to skip immediately. Internal SPA route
 * switches never re-mount `#app-splash`, so every initial page load/reload shows it.
 * Under `prefers-reduced-motion: reduce`, CSS/WebGL animations stay static and the
 * element removes cleanly without a fade transition once the timer completes.
 */
export function dismissWebsiteSplash(onDone?: () => void): void {
  if (typeof document === 'undefined' || typeof window === 'undefined') {
    onDone?.();
    return;
  }

  const el = document.getElementById(SPLASH_ID);
  if (!el) {
    onDone?.();
    return;
  }

  const reducedMotion =
    typeof window.matchMedia === 'function' &&
    window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  let finished = false;
  let fadeTimer = 0;
  let waitTimer = 0;

  const cleanupSkipListeners = () => {
    el.removeEventListener('click', beginDismiss);
    window.removeEventListener('keydown', handleKey);
  };

  const finish = () => {
    if (finished) return;
    finished = true;
    clearTimeout(waitTimer);
    clearTimeout(fadeTimer);
    cleanupSkipListeners();
    el.removeEventListener('transitionend', finish);
    stopSplashBackground();
    el.remove();
    onDone?.();
  };

  const beginDismiss = () => {
    if (finished || el.classList.contains(LEAVING_CLASS)) return;
    clearTimeout(waitTimer);
    cleanupSkipListeners();
    if (reducedMotion) {
      finish();
      return;
    }
    el.classList.add(LEAVING_CLASS);
    el.addEventListener('transitionend', finish, { once: true });
    fadeTimer = window.setTimeout(finish, FALLBACK_REMOVE_MS);
  };

  const handleKey = (e: KeyboardEvent) => {
    if (e.key === 'Escape' || e.key === 'Enter' || e.key === ' ') {
      beginDismiss();
    }
  };

  el.addEventListener('click', beginDismiss);
  window.addEventListener('keydown', handleKey);

  const startedAt = (window as SplashWindow).__SANDBOX_IT_SPLASH_START__;
  const elapsed = typeof startedAt === 'number' ? Math.max(0, nowMs() - startedAt) : 0;
  const remaining = Math.max(0, SPLASH_DISPLAY_MS - elapsed);

  if (remaining === 0) {
    beginDismiss();
  } else {
    waitTimer = window.setTimeout(beginDismiss, remaining);
  }
}
