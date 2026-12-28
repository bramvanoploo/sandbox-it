import { en } from './en';
import type { Locale, LocaleMeta, Messages } from './types';

export const LOCALE_STORAGE_KEY = 'sandbox-it-web-locale';

export const LOCALE_META: readonly LocaleMeta[] = [
  { code: 'en', nativeName: 'English', englishName: 'English', dir: 'ltr' },
  { code: 'zh', nativeName: '中文', englishName: 'Chinese', dir: 'ltr' },
  { code: 'hi', nativeName: 'हिन्दी', englishName: 'Hindi', dir: 'ltr' },
  { code: 'es', nativeName: 'Español', englishName: 'Spanish', dir: 'ltr' },
  { code: 'ar', nativeName: 'العربية', englishName: 'Arabic', dir: 'rtl' },
  { code: 'fr', nativeName: 'Français', englishName: 'French', dir: 'ltr' },
  { code: 'bn', nativeName: 'বাংলা', englishName: 'Bengali', dir: 'ltr' },
  { code: 'pt', nativeName: 'Português', englishName: 'Portuguese', dir: 'ltr' },
  { code: 'nl', nativeName: 'Nederlands', englishName: 'Dutch', dir: 'ltr' },
  { code: 'sv', nativeName: 'Svenska', englishName: 'Swedish', dir: 'ltr' },
  { code: 'fi', nativeName: 'Suomi', englishName: 'Finnish', dir: 'ltr' },
  { code: 'it', nativeName: 'Italiano', englishName: 'Italian', dir: 'ltr' },
  { code: 'de', nativeName: 'Deutsch', englishName: 'German', dir: 'ltr' },
  { code: 'ja', nativeName: '日本語', englishName: 'Japanese', dir: 'ltr' },
];

export const AVAILABLE_LOCALES: readonly Locale[] = LOCALE_META.map((m) => m.code);

const LOCALE_META_MAP = new Map<Locale, LocaleMeta>(LOCALE_META.map((m) => [m.code, m]));

const LOCALE_LOADERS: Record<Exclude<Locale, 'en'>, () => Promise<Messages>> = {
  zh: () => import('./locales/zh').then((m) => m.zh),
  hi: () => import('./locales/hi').then((m) => m.hi),
  es: () => import('./locales/es').then((m) => m.es),
  ar: () => import('./locales/ar').then((m) => m.ar),
  fr: () => import('./locales/fr').then((m) => m.fr),
  bn: () => import('./locales/bn').then((m) => m.bn),
  pt: () => import('./locales/pt').then((m) => m.pt),
  nl: () => import('./locales/nl').then((m) => m.nl),
  sv: () => import('./locales/sv').then((m) => m.sv),
  fi: () => import('./locales/fi').then((m) => m.fi),
  it: () => import('./locales/it').then((m) => m.it),
  de: () => import('./locales/de').then((m) => m.de),
  ja: () => import('./locales/ja').then((m) => m.ja),
};

export function getLocaleMeta(code: Locale): LocaleMeta {
  return LOCALE_META_MAP.get(code) ?? LOCALE_META[0];
}

export function formatMessage(
  template: string,
  vars: Record<string, string | number>,
): string {
  return template.replace(/\{([a-zA-Z0-9_]+)\}/g, (match, key: string) =>
    Object.prototype.hasOwnProperty.call(vars, key) ? String(vars[key]) : match,
  );
}

export function matchBrowserLocale(languages: readonly string[]): Locale {
  for (const raw of languages) {
    if (!raw) continue;
    const normalized = raw.trim().toLowerCase();
    if (AVAILABLE_LOCALES.includes(normalized as Locale)) {
      return normalized as Locale;
    }
    const base = normalized.split('-')[0];
    if (AVAILABLE_LOCALES.includes(base as Locale)) {
      return base as Locale;
    }
  }
  return 'en';
}

function readStoredLocale(): Locale | null {
  try {
    const saved = localStorage.getItem(LOCALE_STORAGE_KEY);
    if (saved && AVAILABLE_LOCALES.includes(saved as Locale)) {
      return saved as Locale;
    }
  } catch {
    // Storage unavailable or restricted.
  }
  return null;
}

function detectInitialLocale(): Locale {
  const stored = readStoredLocale();
  if (stored) return stored;
  if (typeof navigator !== 'undefined') {
    const langs =
      Array.isArray(navigator.languages) && navigator.languages.length > 0
        ? navigator.languages
        : navigator.language
          ? [navigator.language]
          : [];
    return matchBrowserLocale(langs);
  }
  return 'en';
}

function syncDocumentAttrs(locale: Locale, messages: Messages): void {
  if (typeof document === 'undefined') return;
  const meta = getLocaleMeta(locale);
  document.documentElement.lang = locale;
  document.documentElement.dir = meta.dir;

  const splashEl = document.getElementById('app-splash');
  if (splashEl) {
    splashEl.setAttribute('aria-label', messages.splash.ariaLabel);
    const caption = splashEl.querySelector('.splash-caption');
    if (caption) caption.textContent = messages.splash.caption;
    const notice = splashEl.querySelector('.splash-notice');
    if (notice) notice.textContent = messages.earlyDev.splashLabel;
  }

  const descMeta = document.querySelector('meta[name="description"]');
  if (descMeta) {
    descMeta.setAttribute('content', messages.meta.description);
  }
}

class I18nStore {
  locale = $state<Locale>('en');
  loading = $state<boolean>(false);
  private cache = $state<Partial<Record<Locale, Messages>>>({ en });
  private requestSeq = 0;

  get dir(): 'ltr' | 'rtl' {
    return getLocaleMeta(this.locale).dir;
  }

  get meta(): LocaleMeta {
    return getLocaleMeta(this.locale);
  }

  get messages(): Messages {
    return this.cache[this.locale] ?? en;
  }

  t(template: string, vars?: Record<string, string | number>): string {
    return vars ? formatMessage(template, vars) : template;
  }

  async init(): Promise<void> {
    const initial = detectInitialLocale();
    if (initial !== 'en') {
      await this.setLocale(initial, { persist: false });
    } else {
      syncDocumentAttrs('en', en);
    }
  }

  async setLocale(next: Locale, opts?: { persist?: boolean }): Promise<void> {
    if (!AVAILABLE_LOCALES.includes(next)) return;
    const seq = ++this.requestSeq;
    const persist = opts?.persist !== false;

    let dict = this.cache[next];
    if (!dict && next !== 'en') {
      this.loading = true;
      try {
        dict = await LOCALE_LOADERS[next]();
        this.cache = { ...this.cache, [next]: dict };
      } catch (err) {
        console.warn(`[website] Failed to load locale "${next}"`, err);
        return;
      } finally {
        if (seq === this.requestSeq) {
          this.loading = false;
        }
      }
    }

    if (seq !== this.requestSeq) return;
    this.locale = next;
    syncDocumentAttrs(next, dict ?? en);

    if (persist) {
      try {
        localStorage.setItem(LOCALE_STORAGE_KEY, next);
      } catch {
        // Ignore storage errors.
      }
    }
  }
}

export const i18n = new I18nStore();

if (typeof document !== 'undefined') {
  syncDocumentAttrs(i18n.locale, en);
}
