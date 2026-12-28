import { describe, expect, it } from 'vitest';
import { en } from './en';
import {
  AVAILABLE_LOCALES,
  formatMessage,
  getLocaleMeta,
  LOCALE_META,
  matchBrowserLocale,
} from './index.svelte';
import type { Locale, Messages } from './types';

function assertSameShapeAndNonEmpty(
  actual: unknown,
  expected: unknown,
  path: string,
  locale: string,
): void {
  if (typeof expected === 'string') {
    expect(typeof actual, `${locale}:${path} should be string`).toBe('string');
    expect((actual as string).trim().length, `${locale}:${path} should be non-empty`).toBeGreaterThan(
      0,
    );
    return;
  }
  if (Array.isArray(expected)) {
    expect(Array.isArray(actual), `${locale}:${path} should be array`).toBe(true);
    expect((actual as unknown[]).length, `${locale}:${path} length mismatch`).toBe(expected.length);
    for (let i = 0; i < expected.length; i++) {
      assertSameShapeAndNonEmpty((actual as unknown[])[i], expected[i], `${path}[${i}]`, locale);
    }
    return;
  }
  if (expected && typeof expected === 'object') {
    expect(actual && typeof actual === 'object', `${locale}:${path} should be object`).toBe(true);
    const expObj = expected as Record<string, unknown>;
    const actObj = actual as Record<string, unknown>;
    expect(Object.keys(actObj).sort(), `${locale}:${path} keys mismatch`).toEqual(
      Object.keys(expObj).sort(),
    );
    for (const key of Object.keys(expObj)) {
      assertSameShapeAndNonEmpty(actObj[key], expObj[key], `${path}.${key}`, locale);
    }
  }
}

async function loadLocale(code: Locale): Promise<Messages> {
  if (code === 'en') return en;
  const mod = (await import(`./locales/${code}.ts`)) as Record<string, Messages>;
  return mod[code];
}

describe('i18n', () => {
  it('interpolates template variables and leaves unknown placeholders untouched', () => {
    expect(formatMessage('Download v{version}', { version: '0.5.0' })).toBe('Download v0.5.0');
    expect(formatMessage('Hello {missing}', { version: '0.5.0' })).toBe('Hello {missing}');
  });

  it('registers all 14 requested locales with Arabic as RTL and others as LTR', () => {
    expect(AVAILABLE_LOCALES).toEqual([
      'en',
      'zh',
      'hi',
      'es',
      'ar',
      'fr',
      'bn',
      'pt',
      'nl',
      'sv',
      'fi',
      'it',
      'de',
      'ja',
    ]);
    expect(LOCALE_META).toHaveLength(14);
    expect(getLocaleMeta('ar').dir).toBe('rtl');
    for (const code of AVAILABLE_LOCALES) {
      if (code !== 'ar') {
        expect(getLocaleMeta(code).dir, `${code} should be ltr`).toBe('ltr');
      }
    }
  });

  it('auto-matches browser languages with regional tags and falls back to English', () => {
    expect(matchBrowserLocale(['nl-NL', 'en-US'])).toBe('nl');
    expect(matchBrowserLocale(['zh-CN'])).toBe('zh');
    expect(matchBrowserLocale(['pt-BR'])).toBe('pt');
    expect(matchBrowserLocale(['ar-SA'])).toBe('ar');
    expect(matchBrowserLocale(['sv-SE'])).toBe('sv');
    expect(matchBrowserLocale(['fi-FI'])).toBe('fi');
    expect(matchBrowserLocale(['ja-JP'])).toBe('ja');
    expect(matchBrowserLocale(['ko-KR', 'tr-TR'])).toBe('en');
    expect(matchBrowserLocale(['ko-KR', 'de-AT'])).toBe('de');
    expect(matchBrowserLocale([])).toBe('en');
  });

  it('validates all 14 locale dictionaries for parity, placeholders, anchors, and no AUR', async () => {
    const expectedTabIds = en.walkthrough.step3.tabs.map((t) => t.id);
    const expectedShots = en.walkthrough.step3.tabs.map((t) => t.screenshot);
    const expectedAnchors = en.walkthrough.progressItems.map((p) => p.href);

    for (const code of AVAILABLE_LOCALES) {
      const dict = await loadLocale(code);
      assertSameShapeAndNonEmpty(dict, en, 'root', code);

      expect(dict.common.badgeVersion, `${code} common.badgeVersion`).toContain('{version}');
      expect(dict.home.badge, `${code} home.badge`).toContain('{version}');
      expect(dict.home.secondaryCta, `${code} home.secondaryCta`).toContain('{version}');
      expect(dict.download.title, `${code} download.title`).toContain('{version}');
      expect(dict.download.releaseBadge, `${code} download.releaseBadge`).toContain('{version}');

      expect(
        dict.walkthrough.step3.tabs.map((t) => t.id),
        `${code} tab ids`,
      ).toEqual(expectedTabIds);
      expect(
        dict.walkthrough.step3.tabs.map((t) => t.screenshot),
        `${code} tab screenshots`,
      ).toEqual(expectedShots);
      expect(
        dict.walkthrough.progressItems.map((p) => p.href),
        `${code} progress anchors`,
      ).toEqual(expectedAnchors);

      const dlSerialized = JSON.stringify(dict.download).toLowerCase();
      expect(dlSerialized, `${code} should omit AUR`).not.toMatch(/\baur\b/);
      expect(dlSerialized, `${code} should omit yay`).not.toMatch(/\byay\b/);
      expect(dlSerialized, `${code} should omit paru`).not.toMatch(/\bparu\b/);
    }
  });
});
