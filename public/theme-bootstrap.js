// Applies the last known theme before first paint so startup never flashes
// the light default while the app boots. Written by themeStore.apply().
try {
  const root = document.documentElement;
  const saved = JSON.parse(localStorage.getItem('sandbox-it-theme-bootstrap') || 'null');
  const isHex = (v) => typeof v === 'string' && /^#[0-9a-f]{6}$/i.test(v);

  if (saved && typeof saved.dark === 'boolean') {
    root.classList.toggle('dark', saved.dark);
    if (isHex(saved.bg)) root.style.setProperty('--background', saved.bg);
    if (isHex(saved.fg)) root.style.setProperty('--foreground', saved.fg);
    if (isHex(saved.primary)) root.style.setProperty('--primary', saved.primary);
  } else if (window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches) {
    root.classList.add('dark');
  }
} catch {
  // Corrupt or unavailable storage: keep the default palette.
}
