import { expect, describe, it } from 'bun:test';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import {
  CAPABILITY_KEYS,
  applyDeltas,
  buildPresetConfig,
  type CatalogDefaults,
  type Category,
} from './build-catalog';

interface Fixture {
  category: Category;
  preset: string;
  appType: string;
  defaults: CatalogDefaults;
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
    const cfg = buildPresetConfig(fixture.category, fixture.preset, fixture.appType, null);
    applyDeltas(cfg, fixture.defaults);

    // Mirror the Rust side's unknown-capability-key guard: the fixture may
    // only use real capability keys (zod rejects them at entry validation).
    for (const key of Object.keys(fixture.defaults.extra_capabilities ?? {})) {
      expect(CAPABILITY_KEYS).toContain(key);
    }

    for (const path of fixture.expected.allow_write_contains) {
      expect(cfg.filesystem.allowWrite).toContain(path);
      expect(cfg.filesystem.allowWrite.filter((p) => p === path)).toHaveLength(1);
    }
    for (const domain of fixture.expected.allowed_domains_contains) {
      expect(cfg.network.allowedDomains).toContain(domain);
      expect(cfg.network.allowedDomains.filter((d) => d === domain)).toHaveLength(1);
    }
    for (const cap of fixture.expected.capabilities_true) {
      expect(cfg.capabilities[cap]).toBe(true);
    }
  });
});
