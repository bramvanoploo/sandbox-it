import { invoke } from '@tauri-apps/api/core';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { type AppSettings, clampScale, DEFAULT_APP_SETTINGS } from './settings';

class SettingsStore {
  appSettings = $state<AppSettings>({ ...DEFAULT_APP_SETTINGS });

  get scale(): number {
    return this.appSettings.scale;
  }

  async init(): Promise<void> {
    try {
      this.appSettings = {
        ...DEFAULT_APP_SETTINGS,
        ...(await invoke<Partial<AppSettings>>('get_app_settings')),
      };
    } catch {
      // Keep defaults outside Tauri or when loading fails.
    }
    this.apply();
  }

  async setAppSetting(key: keyof AppSettings, value: boolean | string | number): Promise<void> {
    const previous = this.appSettings;
    this.appSettings = { ...previous, [key]: value };
    try {
      await invoke('set_app_settings', { settings: this.appSettings });
    } catch (err) {
      // Revert only this key: a concurrent call may have persisted a different one.
      this.appSettings = { ...this.appSettings, [key]: previous[key] };
      if (key === 'scale') this.apply();
      console.warn('Failed to save app settings', err);
    }
  }

  setScale(next: number, persist = true): void {
    const clamped = clampScale(next);
    if (persist) {
      void this.setAppSetting('scale', clamped);
    } else {
      this.appSettings = { ...this.appSettings, scale: clamped };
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