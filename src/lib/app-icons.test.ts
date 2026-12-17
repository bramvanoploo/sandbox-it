import { describe, expect, it } from 'vitest';
import { CATEGORY_FALLBACK_ICONS, fallbackIconFor } from './app-icons';
import type { AppCategory } from './types/profile';

const ALL_CATEGORIES: AppCategory[] = [
  'ai-agent',
  'web-browser',
  'audio-production',
  'video-creative',
  'productivity-chat',
  'system-utility',
  'desktop-utility',
  'cli-tool',
  'background-service',
];

describe('category fallback icons', () => {
  it('maps every category to a component', () => {
    for (const category of ALL_CATEGORIES) {
      expect(CATEGORY_FALLBACK_ICONS[category]).toBeDefined();
    }
  });

  it('resolves known categories and falls back for unknown ones', () => {
    expect(fallbackIconFor('web-browser')).toBe(CATEGORY_FALLBACK_ICONS['web-browser']);
    expect(fallbackIconFor(null)).toBeDefined();
    expect(fallbackIconFor(undefined)).toBeDefined();
    expect(fallbackIconFor('bogus' as AppCategory)).toBe(CATEGORY_FALLBACK_ICONS['desktop-utility']);
  });
});
