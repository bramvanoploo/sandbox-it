import type { ThemeMode } from './types/sandbox';

export const MIN_SCALE = 0.8;
export const MAX_SCALE = 1.5;

export function clampScale(value: number): number {
  return Math.min(MAX_SCALE, Math.max(MIN_SCALE, value));
}

export type BackgroundAnimationMode = 'animated' | 'static' | 'off';

export interface AppSettings {
  start_on_login: boolean;
  start_hidden: boolean;
  close_to_tray: boolean;
  per_app_tray_icons: boolean;
  scale: number;
  theme_mode: ThemeMode;
  background_animation: BackgroundAnimationMode;
  update_checks: boolean;
  dismissed_update_version: string;
  notes_seen_version: string;
}

export const DEFAULT_APP_SETTINGS: AppSettings = {
  start_on_login: false,
  start_hidden: false,
  close_to_tray: false,
  per_app_tray_icons: false,
  scale: 1,
  theme_mode: 'system-full',
  background_animation: 'static',
  update_checks: true,
  dismissed_update_version: '',
  notes_seen_version: '',
};