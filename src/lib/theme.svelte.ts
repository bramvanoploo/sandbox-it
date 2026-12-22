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
    if (this.mode === 'light' || this.mode === 'dark') {
      return this.mode;
    }
    if (this.mode === 'system-full') {
      const bg = normalizeHexColor(this.systemTheme?.palette?.background);
      if (bg) return isDarkHexColor(bg) ? 'dark' : 'light';
    }
    return this.systemTheme?.colorScheme ?? (this.prefersDark ? 'dark' : 'light');
  }

  get sourceLabel(): string {
    if (this.mode === 'light') return 'Manual (Light)';
    if (this.mode === 'dark') return 'Manual (Dark)';
    const src = this.systemTheme?.source ?? 'system';
    return this.mode === 'system-accent' ? `${src} (Accent only)` : src;
  }

  /** Background the UI will show for the current theme; persisted so the
   * pre-paint bootstrap can paint it before the first frame. */
  initialBackground(): string {
    if (this.mode === 'system-full') {
      const bg = normalizeHexColor(this.systemTheme?.palette?.background);
      if (bg) return bg;
    }
    return this.effectiveScheme === 'dark' ? DARK_BACKGROUND : LIGHT_BACKGROUND;
  }

  /** Foreground text color for the pre-paint loading splash. */
  initialForeground(): string {
    if (this.mode === 'system-full') {
      const fg = normalizeHexColor(this.systemTheme?.palette?.foreground);
      if (fg) return fg;
    }
    return this.effectiveScheme === 'dark' ? DARK_FOREGROUND : LIGHT_FOREGROUND;
  }

  /** Primary accent color for the pre-paint loading splash. */
  initialPrimary(): string {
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

    const isDark = this.effectiveScheme === 'dark';
    root.classList.toggle('dark', isDark);
    this.persistBootstrap(isDark);

    if (this.mode === 'light' || this.mode === 'dark' || !this.systemTheme) {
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
