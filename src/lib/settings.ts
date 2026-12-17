export const MIN_SCALE = 0.8;
export const MAX_SCALE = 1.5;
export const DEFAULT_SCALE = 1;

export function clampScale(value: number): number {
  return Math.min(MAX_SCALE, Math.max(MIN_SCALE, value));
}

export interface AppSettings {
  start_on_login: boolean;
  start_hidden: boolean;
  close_to_tray: boolean;
}

export const DEFAULT_APP_SETTINGS: AppSettings = {
  start_on_login: false,
  start_hidden: false,
  close_to_tray: false,
};

export function parseScale(raw: string | null): number | null {
  if (!raw?.trim()) return null;
  const parsed = Number(raw);
  if (!Number.isFinite(parsed)) return null;
  return clampScale(parsed);
}