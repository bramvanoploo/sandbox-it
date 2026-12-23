import { invoke } from '@tauri-apps/api/core';
import { settingsStore } from './settings.svelte';
import type { SystemTheme, ThemeMode } from './types/sandbox';
import { contrastForeground, isDarkHexColor, normalizeHexColor } from './theme-color';

// Mirror the light/dark defaults in src/app.css; used for the pre-paint
// bootstrap so the first frame matches the last known theme.
const LIGHT_BACKGROUND = '#f4f4f5';
const DARK_BACKGROUND = '#0b0e12';
const LIGHT_FOREGROUND = '#18181b';
const DARK_FOREGROUND = '#f4f4f5';
const LIGHT_PRIMARY = '#2563eb';
const DARK_PRIMARY = '#3b82f6';
const BOOTSTRAP_KEY = 'sandbox-it-theme-bootstrap';

interface NamedThemeMeta {
  scheme: 'light' | 'dark';
  label: string;
  background: string;
  foreground: string;
  primary: string;
}

const NAMED_THEMES: Partial<Record<ThemeMode, NamedThemeMeta>> = {
  'sudo-systems-dark': {
    scheme: 'dark',
    label: 'Sudo Systems (Dark)',
    background: '#18191b',
    foreground: '#f1f2f3',
    primary: '#ee7f00',
  },
  'sudo-systems-light': {
    scheme: 'light',
    label: 'Sudo Systems (Light)',
    background: '#f2f2f3',
    foreground: '#262729',
    primary: '#ee7f00',
  },
};

function updateFavicon(frame: string, primary: string) {
  if (typeof document === 'undefined') return;
  const link = document.querySelector<HTMLLinkElement>('link[rel="icon"][type="image/svg+xml"]');
  if (!link) return;
  const svg =
    `<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64" fill="none">` +
    `<polygon points="32,7 53.65,19.5 53.65,44.5 32,57 10.35,44.5 10.35,19.5" stroke="${frame}" stroke-width="3.9" stroke-linejoin="round"/>` +
    `<polygon points="32,19.5 42.8,25.75 32,32 21.2,25.75" fill="${primary}" fill-opacity="0.9"/>` +
    `<polygon points="21.2,25.75 32,32 32,44.5 21.2,38.25" fill="${primary}" fill-opacity="0.6"/>` +
    `<polygon points="42.8,25.75 32,32 32,44.5 42.8,38.25" fill="${primary}"/>` +
    `</svg>`;
  link.href = `data:image/svg+xml,${encodeURIComponent(svg)}`;
}

const OVERRIDE_VARS = [
  '--primary',
  '--primary-foreground',
  '--ring',
  '--background',
  '--foreground',
  '--card',
  '--card-foreground',
  '--popover',
  '--popover-foreground',
  '--border',
  '--input',
  '--muted',
  '--secondary',
  '--secondary-foreground',
  '--accent',
  '--accent-foreground',
] as const;

function clearOverrides(root: HTMLElement) {
  for (const name of OVERRIDE_VARS) {
    root.style.removeProperty(name);
  }
}

class ThemeStore {
  systemTheme = $state<SystemTheme | null>(null);
  prefersDark = $state<boolean>(
    typeof window !== 'undefined' &&
      window.matchMedia('(prefers-color-scheme: dark)').matches,
  );

  private initialized = false;

  get mode(): ThemeMode {
    return settingsStore.appSettings.theme_mode;
  }

  get effectiveScheme(): 'light' | 'dark' {
    const named = NAMED_THEMES[this.mode];
    if (named) return named.scheme;
    if (this.mode === 'light' || this.mode === 'dark') {
      return this.mode;
    }
    if (this.mode === 'system-full') {
      const bg = normalizeHexColor(this.systemTheme?.palette?.background);
      if (bg) return isDarkHexColor(bg) ? 'dark' : 'light';
    }
    return this.systemTheme?.colorScheme ?? (this.prefersDark ? 'dark' : 'light');
  }

  get hasSystemPalette(): boolean {
    const p = this.systemTheme?.palette;
    if (!p) return false;
    return Boolean(
      normalizeHexColor(p.background) ||
        normalizeHexColor(p.foreground) ||
        normalizeHexColor(p.card) ||
        normalizeHexColor(p.border) ||
        normalizeHexColor(p.muted),
    );
  }

  get sourceLabel(): string {
    const named = NAMED_THEMES[this.mode];
    if (named) return named.label;
    if (this.mode === 'light') return 'Manual (Light)';
    if (this.mode === 'dark') return 'Manual (Dark)';
    const src = this.systemTheme?.source ?? 'system';
    return this.mode === 'system-accent' && this.hasSystemPalette ? `${src} (Accent only)` : src;
  }

  /** Background the UI will show for the current theme; persisted so the
   * pre-paint bootstrap can paint it before the first frame. */
  initialBackground(): string {
    const named = NAMED_THEMES[this.mode];
    if (named) return named.background;
    if (this.mode === 'system-full') {
      const bg = normalizeHexColor(this.systemTheme?.palette?.background);
      if (bg) return bg;
    }
    return this.effectiveScheme === 'dark' ? DARK_BACKGROUND : LIGHT_BACKGROUND;
  }

  /** Foreground text color for the pre-paint loading splash. */
  initialForeground(): string {
    const named = NAMED_THEMES[this.mode];
    if (named) return named.foreground;
    if (this.mode === 'system-full') {
      const fg = normalizeHexColor(this.systemTheme?.palette?.foreground);
      if (fg) return fg;
    }
    return this.effectiveScheme === 'dark' ? DARK_FOREGROUND : LIGHT_FOREGROUND;
  }

  /** Primary accent color for the pre-paint loading splash. */
  initialPrimary(): string {
    const named = NAMED_THEMES[this.mode];
    if (named) return named.primary;
    if (this.mode === 'system-accent' || this.mode === 'system-full') {
      const accent = normalizeHexColor(this.systemTheme?.accentColor);
      if (accent) return accent;
    }
    return this.effectiveScheme === 'dark' ? DARK_PRIMARY : LIGHT_PRIMARY;
  }

  async init() {
    if (this.initialized || typeof window === 'undefined') return;
    this.initialized = true;

    const mq = window.matchMedia('(prefers-color-scheme: dark)');
    mq.addEventListener('change', (ev) => {
      this.prefersDark = ev.matches;
      this.apply();
    });

    this.apply();
    await this.refreshSystemTheme();
  }

  async refreshSystemTheme() {
    try {
      this.systemTheme = await invoke<SystemTheme>('get_system_theme');
    } catch {
      this.systemTheme = {
        colorScheme: this.prefersDark ? 'dark' : 'light',
        accentColor: null,
        source: 'browser-fallback',
        palette: null,
      };
    }
    this.apply();
  }

  setMode(next: ThemeMode) {
    void settingsStore.setAppSetting('theme_mode', next);
    this.apply();
  }

  private persistBootstrap(isDark: boolean) {
    try {
      localStorage.setItem(
        BOOTSTRAP_KEY,
        JSON.stringify({
          dark: isDark,
          bg: this.initialBackground(),
          fg: this.initialForeground(),
          primary: this.initialPrimary(),
        }),
      );
    } catch {
      // Storage unavailable (tests, private mode): the bootstrap is best-effort.
    }
  }

  apply() {
    if (typeof document === 'undefined') return;
    const root = document.documentElement;
    clearOverrides(root);

    const named = NAMED_THEMES[this.mode];
    if (named) {
      root.dataset.theme = this.mode;
    } else {
      delete root.dataset.theme;
    }

    const isDark = this.effectiveScheme === 'dark';
    root.classList.toggle('dark', isDark);
    this.persistBootstrap(isDark);
    updateFavicon(this.initialForeground(), this.initialPrimary());

    if (named || this.mode === 'light' || this.mode === 'dark' || !this.systemTheme) {
      return;
    }

    const accent = normalizeHexColor(this.systemTheme.accentColor);
    if (accent) {
      root.style.setProperty('--primary', accent);
      root.style.setProperty('--primary-foreground', contrastForeground(accent));
      root.style.setProperty('--ring', accent);
    }

    if (this.mode === 'system-full' && this.systemTheme.palette) {
      const p = this.systemTheme.palette;
      const bg = normalizeHexColor(p.background);
      const fg = normalizeHexColor(p.foreground);
      const card = normalizeHexColor(p.card);
      const border = normalizeHexColor(p.border);
      const muted = normalizeHexColor(p.muted);

      if (bg) root.style.setProperty('--background', bg);
      if (fg) {
        root.style.setProperty('--foreground', fg);
        root.style.setProperty('--card-foreground', fg);
        root.style.setProperty('--popover-foreground', fg);
      }
      if (card) {
        root.style.setProperty('--card', card);
        root.style.setProperty('--popover', card);
        if (!fg) {
          const cardFg = contrastForeground(card);
          root.style.setProperty('--card-foreground', cardFg);
          root.style.setProperty('--popover-foreground', cardFg);
        }
      }
      if (border) {
        root.style.setProperty('--border', border);
        root.style.setProperty('--input', border);
      }
      if (muted) {
        const mutedFg = contrastForeground(muted);
        root.style.setProperty('--muted', muted);
        root.style.setProperty('--secondary', muted);
        root.style.setProperty('--secondary-foreground', mutedFg);
        root.style.setProperty('--accent', muted);
        root.style.setProperty('--accent-foreground', mutedFg);
      }
    }
  }
}

export const themeStore = new ThemeStore();
