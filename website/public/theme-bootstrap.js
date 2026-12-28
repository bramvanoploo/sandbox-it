// Applies the saved theme (or OS prefers-color-scheme) and saved locale
// (or browser language, defaulting to English) before first paint so reloads
// never flash the wrong theme or LTR/RTL direction.
try {
  const root = document.documentElement;
  const savedTheme = localStorage.getItem('sandbox-it-web-theme');
  if (savedTheme === 'dark') {
    root.classList.add('dark');
  } else if (savedTheme === 'light') {
    root.classList.remove('dark');
  } else if (window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches) {
    root.classList.add('dark');
  }

  const supported = ['en', 'zh', 'hi', 'es', 'ar', 'fr', 'bn', 'pt', 'nl', 'sv', 'fi', 'it', 'de', 'ja'];
  const rtl = ['ar'];
  let resolved = 'en';

  const savedLocale = localStorage.getItem('sandbox-it-web-locale');
  if (savedLocale && supported.includes(savedLocale.toLowerCase())) {
    resolved = savedLocale.toLowerCase();
  } else if (typeof navigator !== 'undefined') {
    const langs =
      Array.isArray(navigator.languages) && navigator.languages.length > 0
        ? navigator.languages
        : navigator.language
          ? [navigator.language]
          : [];
    for (const raw of langs) {
      if (typeof raw !== 'string') continue;
      const base = raw.trim().toLowerCase().split('-')[0];
      if (supported.includes(base)) {
        resolved = base;
        break;
      }
    }
  }

  root.lang = resolved;
  root.dir = rtl.includes(resolved) ? 'rtl' : 'ltr';
} catch {
  // Storage or navigator unavailable: keep default light LTR English.
}
