export type ThemePreference = 'light' | 'dark' | 'system';
export type ColorScheme = 'light' | 'dark';

export const THEME_STORAGE_KEY = 'sandbox-it-web-theme';

const LIGHT_FRAME = '#18181b';
const DARK_FRAME = '#f4f4f5';
const LIGHT_PRIMARY = '#2563eb';
const DARK_PRIMARY = '#3b82f6';

export function resolveScheme(preference: ThemePreference, prefersDark: boolean): ColorScheme {
  if (preference === 'dark') return 'dark';
  if (preference === 'light') return 'light';
  return prefersDark ? 'dark' : 'light';
}

export function readStoredPreference(): ThemePreference {
  try {
    const raw = localStorage.getItem(THEME_STORAGE_KEY);
    if (raw === 'dark' || raw === 'light') return raw;
  } catch {
    // Storage unavailable or blocked: fall back to system preference.
  }
  return 'system';
}

export function writeStoredPreference(preference: ThemePreference): void {
  try {
    if (preference === 'system') {
      localStorage.removeItem(THEME_STORAGE_KEY);
    } else {
      localStorage.setItem(THEME_STORAGE_KEY, preference);
    }
  } catch {
    // Storage unavailable or blocked: preference stays in memory for this visit.
  }
}

function updateFavicon(scheme: ColorScheme): void {
  if (typeof document === 'undefined') return;
  const link = document.querySelector<HTMLLinkElement>('link[rel="icon"][type="image/svg+xml"]');
  if (!link) return;
  const frame = scheme === 'dark' ? DARK_FRAME : LIGHT_FRAME;
  const primary = scheme === 'dark' ? DARK_PRIMARY : LIGHT_PRIMARY;
  const svg =
    `<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64" fill="none">` +
    `<polygon points="32,7 53.65,19.5 53.65,44.5 32,57 10.35,44.5 10.35,19.5" stroke="${frame}" stroke-width="3.9" stroke-linejoin="round"/>` +
    `<polygon points="32,19.5 42.8,25.75 32,32 21.2,25.75" fill="${primary}" fill-opacity="0.9"/>` +
    `<polygon points="21.2,25.75 32,32 32,44.5 21.2,38.25" fill="${primary}" fill-opacity="0.6"/>` +
    `<polygon points="42.8,25.75 32,32 32,44.5 42.8,38.25" fill="${primary}"/>` +
    `</svg>`;
  link.href = `data:image/svg+xml,${encodeURIComponent(svg)}`;
}

class ThemeStore {
  preference = $state<ThemePreference>(readStoredPreference());
  prefersDark = $state<boolean>(
    typeof window !== 'undefined' &&
      typeof window.matchMedia === 'function' &&
      window.matchMedia('(prefers-color-scheme: dark)').matches,
  );
  private initialized = false;

  get scheme(): ColorScheme {
    return resolveScheme(this.preference, this.prefersDark);
  }

  init(): void {
    if (this.initialized || typeof window === 'undefined') return;
    this.initialized = true;
    if (typeof window.matchMedia === 'function') {
      const mq = window.matchMedia('(prefers-color-scheme: dark)');
      this.prefersDark = mq.matches;
      mq.addEventListener('change', (ev) => {
        this.prefersDark = ev.matches;
        this.apply();
      });
    }
    this.apply();
  }

  setPreference(next: ThemePreference): void {
    this.preference = next;
    writeStoredPreference(next);
    this.apply();
  }

  toggle(): void {
    this.setPreference(this.scheme === 'dark' ? 'light' : 'dark');
  }

  apply(): void {
    if (typeof document === 'undefined') return;
    const scheme = this.scheme;
    document.documentElement.classList.toggle('dark', scheme === 'dark');
    updateFavicon(scheme);
  }
}

export const theme = new ThemeStore();
