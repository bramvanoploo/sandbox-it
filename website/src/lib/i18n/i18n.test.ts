import { describe, expect, it } from 'vitest';
import { en } from './en';
import { AVAILABLE_LOCALES, formatMessage } from './index.svelte';

describe('i18n', () => {
  it('interpolates template variables and leaves unknown placeholders untouched', () => {
    expect(formatMessage('Download v{version}', { version: '0.5.0' })).toBe('Download v0.5.0');
    expect(formatMessage('Hello {missing}', { version: '0.5.0' })).toBe('Hello {missing}');
  });

  it('registers English as default locale', () => {
    expect(AVAILABLE_LOCALES).toContain('en');
  });

  it('defines non-empty titles for all 4 routes and copy for all 7 tabs', () => {
    expect(en.meta.titles.home.length).toBeGreaterThan(0);
    expect(en.meta.titles.walkthrough.length).toBeGreaterThan(0);
    expect(en.meta.titles.features.length).toBeGreaterThan(0);
    expect(en.meta.titles.download.length).toBeGreaterThan(0);

    const tabIds = en.walkthrough.step3.tabs.map((t) => t.id);
    expect(tabIds).toEqual([
      'overview',
      'files',
      'network',
      'hardware',
      'credentials',
      'activity',
      'launch',
    ]);
    for (const tab of en.walkthrough.step3.tabs) {
      expect(tab.summary.length).toBeGreaterThan(0);
      expect(tab.points.length).toBe(3);
      expect(tab.screenshotMeta.alt.length).toBeGreaterThan(0);
    }
  });

  it('does not mention AUR or yay/paru on the download page copy', () => {
    const serialized = JSON.stringify(en.download).toLowerCase();
    expect(serialized).not.toMatch(/\baur\b/);
    expect(serialized).not.toMatch(/\byay\b/);
    expect(serialized).not.toMatch(/\bparu\b/);
  });
});
