import { describe, expect, it } from 'vitest';
import { buildCatalogLookupQuery, commandBasename, presetSummaryFor } from './catalog';
import type { DiscoveredApp } from '$lib/types/discovery';
import type { ResolvedCatalogApp } from '$lib/types/catalog';
import type { PresetDefinition } from '$lib/types/profile';

const app = (over: Partial<DiscoveredApp> = {}): DiscoveredApp => ({
  id: 'firefox',
  name: 'Firefox',
  command: '/usr/bin/firefox',
  args: [],
  terminal: false,
  desktopFile: '/usr/share/applications/firefox.desktop',
  categories: [],
  keywords: [],
  mimeTypes: [],
  macosLaunchBlocked: false,
  ...over,
});

describe('buildCatalogLookupQuery', () => {
  it('maps desktop id and command basename to lookup fields', () => {
    expect(buildCatalogLookupQuery(app())).toEqual({
      desktopId: 'firefox',
      flatpakId: 'firefox',
      bundleId: 'firefox',
      binary: 'firefox',
    });
  });

  it('strips paths and trailing slashes from the binary', () => {
    expect(buildCatalogLookupQuery(app({ command: '/opt/Brave/browser/' })).binary).toBe('browser');
  });

  it('omits empty identifiers', () => {
    expect(buildCatalogLookupQuery(app({ id: '  ', command: '' }))).toEqual({});
  });
});

describe('presetSummaryFor', () => {
  const preset: PresetDefinition = {
    id: 'project-only',
    label: 'Project Only',
    summary: 'base summary',
    protectionLevel: 'strict',
    recommended: true,
  };
  const base = {
    id: 'test-app',
    name: 'Test App',
    category: 'ai-agent',
    appType: 'tui',
    tier: 'curated',
    defaults: { extraAllowWrite: [], extraAllowedDomains: [], ownDataDirs: [] },
    presets: {},
  } satisfies ResolvedCatalogApp;
  const catalog = { ...base, presets: { 'project-only': { summary: 'catalog summary' } } };

  it('prefers the catalog override when present', () => {
    expect(presetSummaryFor(preset, catalog)).toBe('catalog summary');
  });

  it('falls back to the base summary on miss or unknown preset', () => {
    expect(presetSummaryFor(preset, null)).toBe('base summary');
    expect(presetSummaryFor(preset, { ...base, presets: {} })).toBe('base summary');
  });
});