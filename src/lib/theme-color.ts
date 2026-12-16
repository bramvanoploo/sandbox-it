const HEX_RE = /^#[0-9a-f]{6}$/i;

export function normalizeHexColor(value: string | null | undefined): string | null {
  if (!value) return null;
  const trimmed = value.trim();
  if (!HEX_RE.test(trimmed)) return null;
  return trimmed.toLowerCase();
}

function srgbToLinear(channel: number): number {
  const c = channel / 255;
  return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
}

function relativeLuminance(hex: string): number {
  const r = Number.parseInt(hex.slice(1, 3), 16);
  const g = Number.parseInt(hex.slice(3, 5), 16);
  const b = Number.parseInt(hex.slice(5, 7), 16);
  return 0.2126 * srgbToLinear(r) + 0.7152 * srgbToLinear(g) + 0.0722 * srgbToLinear(b);
}

export function isDarkHexColor(hex: string): boolean {
  const normalized = normalizeHexColor(hex);
  if (!normalized) return true;
  return relativeLuminance(normalized) < 0.2;
}

export function contrastForeground(hex: string): '#000000' | '#ffffff' {
  const normalized = normalizeHexColor(hex);
  if (!normalized) return '#ffffff';

  const luminance = relativeLuminance(normalized);
  const contrastWithWhite = (1.0 + 0.05) / (luminance + 0.05);
  const contrastWithBlack = (luminance + 0.05) / (0.0 + 0.05);

  return contrastWithBlack > contrastWithWhite ? '#000000' : '#ffffff';
}
