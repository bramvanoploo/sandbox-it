// Applies the last selected website theme (or OS preference) before first paint
// so the loading splash and initial page never flash the wrong color scheme.
try {
  const root = document.documentElement;
  const saved = localStorage.getItem('sandbox-it-web-theme');
  if (saved === 'dark') {
    root.classList.add('dark');
  } else if (saved === 'light') {
    root.classList.remove('dark');
  } else if (window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches) {
    root.classList.add('dark');
  }
} catch {
  // Storage unavailable or restricted: fall back to default light palette.
}
