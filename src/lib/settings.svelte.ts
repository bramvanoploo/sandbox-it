import { getCurrentWebview } from '@tauri-apps/api/webview';
import { clampScale, DEFAULT_SCALE, parseScale } from './settings';

const STORAGE_KEY = 'sandbox-it.ui-scale';

function readStoredScale(): number {
  if (typeof window === 'undefined') return DEFAULT_SCALE;
  try {
    return parseScale(window.localStorage.getItem(STORAGE_KEY)) ?? DEFAULT_SCALE;
  } catch {
    // Ignore storage access failures in restricted webviews
    return DEFAULT_SCALE;
  }
}

class SettingsStore {
  scale = $state(readStoredScale());

  async init(): Promise<void> {
    this.apply();
  }

  setScale(next: number): void {
    this.scale = clampScale(next);
    if (typeof window !== 'undefined') {
      try {
        window.localStorage.setItem(STORAGE_KEY, String(this.scale));
      } catch {
        // Ignore storage failures
      }
    }
    this.apply();
  }

  private apply() {
    // No-op outside Tauri (plain browser dev); native zoom applies the scale there.
    void getCurrentWebview().setZoom(this.scale).catch(() => {});
  }
}

export const settingsStore = new SettingsStore();