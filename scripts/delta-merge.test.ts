import { expect, describe, it } from 'bun:test';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { buildPresetConfig, applyDeltas } from './build-catalog';

interface Fixture {
  category: string;
  preset: string;
  appType: string;
  defaults: Record<string, unknown>;
  expected: {
    allow_write_contains: string[];
    allowed_domains_contains: string[];
    capabilities_true: string[];
  };
}

describe('catalog delta merge parity fixture', () => {
  it('applyDeltas merges every delta into the preset config', () => {
    const fixture: Fixture = JSON.parse(
      readFileSync(join(import.meta.dir, 'fixtures', 'delta-merge.json'), 'utf8'),
    );
    const cfg = buildPresetConfig(
      fixture.category as Parameters<typeof buildPresetConfig>[0],
      fixture.preset,
      fixture.appType as Parameters<typeof buildPresetConfig>[2],
      null,
    );
    applyDeltas(cfg, fixture.defaults as Parameters<typeof applyDeltas>[1]);

    for (const path of fixture.expected.allow_write_contains) {
      expect(cfg.filesystem.allowWrite).toContain(path);
      expect(cfg.filesystem.allowWrite.filter((p) => p === path)).toHaveLength(1);
    }
    for (const domain of fixture.expected.allowed_domains_contains) {
      expect(cfg.network.allowedDomains).toContain(domain);
      expect(cfg.network.allowedDomains.filter((d) => d === domain)).toHaveLength(1);
    }
    for (const cap of fixture.expected.capabilities_true) {
      expect((cfg.capabilities as Record<string, boolean>)[cap]).toBe(true);
    }
  });
});