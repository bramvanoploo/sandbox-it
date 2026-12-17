import { invoke } from '@tauri-apps/api/core';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { type AppSettings, clampScale, DEFAULT_APP_SETTINGS, DEFAULT_SCALE, parseScale } from './settings';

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
  appSettings = $state<AppSettings>({ ...DEFAULT_APP_SETTINGS });

  async init(): Promise<void> {
    try {
      this.appSettings = await invoke<AppSettings>('get_app_settings');
    } catch {
      // Keep defaults outside Tauri or when loading fails.
    }
    this.apply();
  }

  async setAppSetting(key: keyof AppSettings, value: boolean): Promise<void> {
    const previous = this.appSettings;
    this.appSettings = { ...previous, [key]: value };
    try {
      await invoke('set_app_settings', { settings: this.appSettings });
    } catch (err) {
      this.appSettings = previous;
      console.warn('Failed to save app settings', err);
    }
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
    try {
      void getCurrentWebview()
        .setZoom(this.scale)
        .catch((err) => console.warn('Failed to apply interface scale', err));
    } catch {
      // Outside Tauri (browser dev) there is no webview to scale.
    }
  }
}

export const settingsStore = new SettingsStore();