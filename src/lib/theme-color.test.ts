import { describe, expect, it } from 'vitest';
import { contrastForeground, isDarkHexColor, normalizeHexColor } from './theme-color';

describe('normalizeHexColor', () => {
  it('accepts valid 6-digit hex colors and normalizes lowercase', () => {
    expect(normalizeHexColor('#3B82F6')).toBe('#3b82f6');
    expect(normalizeHexColor('  #00ffaa  ')).toBe('#00ffaa');
  });

  it('rejects malformed or unsafe CSS values', () => {
    expect(normalizeHexColor(null)).toBeNull();
    expect(normalizeHexColor(undefined)).toBeNull();
    expect(normalizeHexColor('#123')).toBeNull();
    expect(normalizeHexColor('red; background: url(x)')).toBeNull();
    expect(normalizeHexColor('#gggggg')).toBeNull();
  });
});

describe('contrastForeground', () => {
  it('picks dark text on bright system accents for WCAG readability', () => {
    expect(contrastForeground('#facc15')).toBe('#000000'); // bright yellow
    expect(contrastForeground('#7dcfff')).toBe('#000000'); // light cyan
    expect(contrastForeground('#ffffff')).toBe('#000000');
  });

  it('picks light text on darker system accents', () => {
    expect(contrastForeground('#2563eb')).toBe('#ffffff'); // blue
    expect(contrastForeground('#1e1b4b')).toBe('#ffffff'); // deep indigo
    expect(contrastForeground('#000000')).toBe('#ffffff');
  });
});

describe('isDarkHexColor', () => {
  it('detects dark vs light background hex polarity accurately', () => {
    expect(isDarkHexColor('#1a1b26')).toBe(true);
    expect(isDarkHexColor('#232629')).toBe(true);
    expect(isDarkHexColor('#fafafa')).toBe(false);
    expect(isDarkHexColor('#eff1f5')).toBe(false);
  });
});
