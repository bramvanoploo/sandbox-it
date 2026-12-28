import { en } from './en';
import type { Locale, Messages } from './types';

export const LOCALE_STORAGE_KEY = 'sandbox-it-web-locale';
export const AVAILABLE_LOCALES: readonly Locale[] = ['en'];

const DICTIONARIES: Record<Locale, Messages> = {
  en,
};

export function formatMessage(
  template: string,
  vars: Record<string, string | number>,
): string {
  return template.replace(/\{([a-zA-Z0-9_]+)\}/g, (match, key: string) =>
    Object.prototype.hasOwnProperty.call(vars, key) ? String(vars[key]) : match,
  );
}

function resolveInitialLocale(): Locale {
  try {
    const saved = localStorage.getItem(LOCALE_STORAGE_KEY);
    if (saved && AVAILABLE_LOCALES.includes(saved as Locale)) {
      return saved as Locale;
    }
  } catch {
    // Ignore storage errors
  }

  if (typeof navigator !== 'undefined' && navigator.language) {
    const base = navigator.language.toLowerCase().split('-')[0];
    if (AVAILABLE_LOCALES.includes(base as Locale)) {
      return base as Locale;
    }
  }

  return 'en';
}

class I18nStore {
  locale = $state<Locale>(resolveInitialLocale());

  get messages(): Messages {
    return DICTIONARIES[this.locale] ?? en;
  }

  t(template: string, vars?: Record<string, string | number>): string {
    return vars ? formatMessage(template, vars) : template;
  }

  setLocale(next: Locale): void {
    if (!AVAILABLE_LOCALES.includes(next)) return;
    this.locale = next;
    if (typeof document !== 'undefined') {
      document.documentElement.lang = next;
    }
    try {
      localStorage.setItem(LOCALE_STORAGE_KEY, next);
    } catch {
      // Ignore storage errors
    }
  }
}

export const i18n = new I18nStore();

if (typeof document !== 'undefined') {
  document.documentElement.lang = i18n.locale;
}
