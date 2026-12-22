// Applies the last known theme before first paint so startup never flashes
// the light default while the app boots. Written by themeStore.apply().
try {
  const saved = JSON.parse(localStorage.getItem('sandbox-it-theme-bootstrap') || 'null');
  if (saved && typeof saved.dark === 'boolean') {
    document.documentElement.classList.toggle('dark', saved.dark);
    if (typeof saved.bg === 'string' && /^#[0-9a-f]{6}$/i.test(saved.bg)) {
      document.documentElement.style.setProperty('--background', saved.bg);
    }
  }
} catch {
  // Corrupt or unavailable storage: keep the default palette.
}
