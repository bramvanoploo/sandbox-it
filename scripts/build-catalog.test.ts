import { describe, expect, it } from 'bun:test';
import { mkdir, mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import {
  checkCollisions,
  compileRows,
  loadCatalogEntries,
  resolveEntryConfigs,
  validateEntry,
} from './build-catalog';

const base = {
  id: 'antigravity',
  name: 'Antigravity',
  category: 'ai-agent',
  app_type: 'gui',
  tier: 'curated',
  match: {
    desktop_ids: ['antigravity'],
    flatpak_ids: [],
    bundle_ids: ['com.google.antigravity'],
    binaries: ['antigravity'],
  },
};

describe('validateEntry', () => {
  it('accepts a valid minimal entry', () => {
    expect(validateEntry(base)).toEqual([]);
  });

  it('accepts own_data_dirs in defaults', () => {
    expect(validateEntry({ ...base, defaults: { own_data_dirs: ['~/.config/App'] } })).toEqual([]);
  });

  it('rejects an unknown category', () => {
    expect(validateEntry({ ...base, category: 'games' }).length).toBeGreaterThan(0);
  });

  it('rejects an empty match block', () => {
    const entry = {
      ...base,
      match: { desktop_ids: [], flatpak_ids: [], bundle_ids: [], binaries: [] },
    };
    expect(validateEntry(entry).length).toBeGreaterThan(0);
  });

  it('rejects preset overrides for presets the category does not have', () => {
    const entry = { ...base, presets: { 'safe-browsing': { summary: 'x' } } };
    expect(validateEntry(entry).length).toBeGreaterThan(0);
  });

  it('rejects unknown defaults keys', () => {
    const entry = { ...base, defaults: { unknown_flag: true } };
    expect(validateEntry(entry).length).toBeGreaterThan(0);
  });

  it('rejects distro wrapper identifiers', () => {
    expect(validateEntry({ ...base, match: { ...base.match, desktop_ids: ['omarchy-agent'] } }).length).toBeGreaterThan(0);
    expect(validateEntry({ ...base, match: { ...base.match, desktop_ids: ['org.omarchy.theme'] } }).length).toBeGreaterThan(0);
    expect(validateEntry({ ...base, match: { ...base.match, binaries: ['omarchy-update'] } }).length).toBeGreaterThan(0);
  });

  it('accepts canonical upstream identifiers', () => {
    expect(validateEntry(base)).toEqual([]);
    expect(
      validateEntry({ ...base, match: { ...base.match, flatpak_ids: ['com.valvesoftware.Steam'] } }),
    ).toEqual([]);
  });
});

describe('checkCollisions', () => {
  it('rejects two entries sharing one normalized desktop id', () => {
    const a = { ...base, id: 'firefox', name: 'Firefox' };
    const b = { ...base, id: 'firefox-flatpak', match: { ...base.match, desktop_ids: ['Firefox.DESKTOP'] } };
    const errors = checkCollisions([a, b]);
    expect(errors.length).toBeGreaterThan(0);
    expect(errors.join(' ')).toContain('firefox');
  });

  it('allows the same value under different matcher kinds', () => {
    const a = { ...base, id: 'app-one' };
    const b = { ...base, id: 'app-two', match: { desktop_ids: [], flatpak_ids: ['app-one'], bundle_ids: [], binaries: [] } };
    expect(checkCollisions([a, b])).toEqual([]);
  });

  it('rejects duplicate entry ids', () => {
    const a = { ...base, id: 'firefox' };
    const b = { ...base, id: 'firefox', match: { desktop_ids: [], flatpak_ids: ['org.mozilla.firefox'], bundle_ids: [], binaries: [] } };
    const errors = checkCollisions([a, b]);
    expect(errors.join(' ')).toContain('duplicated');
  });
});

describe('resolveEntryConfigs', () => {
  it('merges deltas onto the inherited preset and passes the runtime schema', () => {
    const entry = {
      ...base,
      app_type: 'tui',
      defaults: {
        extra_allow_write: ['~/config/Antigravity'],
        extra_allowed_domains: ['generativelanguage.googleapis.com:443'],
        extra_capabilities: { display: true, gpu: true },
      },
    };
    const { configs, errors } = resolveEntryConfigs(entry);
    expect(errors).toEqual([]);
    expect(configs.length).toBe(3); // all ai-agent presets

    const projectOnly = configs.find((c) => c.presetId === 'project-only')!;
    const cfg = projectOnly.config as Record<string, any>;
    expect(cfg.filesystem.allowWrite).toContain('~/config/Antigravity');
    expect(cfg.network.allowedDomains).toContain('generativelanguage.googleapis.com:443');
    expect(cfg.capabilities.display).toBe(true);
    expect(cfg.capabilities.gpu).toBe(true);
    expect(cfg.capabilities.pty).toBe(true);
  });

  it('rejects wildcard domains in extra_allowed_domains', () => {
    const entry = { ...base, defaults: { extra_allowed_domains: ['*'] } };
    const { errors } = resolveEntryConfigs(entry);
    expect(errors.length).toBeGreaterThan(0);
  });

  it('merges own_data_dirs into allowWrite', () => {
    const entry = { ...base, defaults: { own_data_dirs: ['~/config/App'] } };
    const { configs, errors } = resolveEntryConfigs(entry);
    expect(errors).toEqual([]);
    const projectOnly = configs.find((c) => c.presetId === 'project-only')!;
    const cfg = projectOnly.config as Record<string, any>;
    expect(cfg.filesystem.allowWrite).toContain('~/config/App');
  });

  it('keeps open-internet presets on network.disabled = true', () => {
    const entry = {
      ...base,
      category: 'web-browser',
      app_type: 'gui',
      defaults: { extra_allowed_domains: ['example.com:443'] },
    };
    const { configs, errors } = resolveEntryConfigs(entry);
    expect(errors).toEqual([]);
    const openIds = new Set(['safe-browsing', 'meetings-ready', 'mic-only-browsing']);
    for (const c of configs) {
      const cfg = c.config as Record<string, any>;
      if (openIds.has(c.presetId)) {
        expect(cfg.network.disabled).toBe(true);
      } else {
        expect(cfg.network.disabled).not.toBe(true);
      }
      expect(cfg.network.allowedDomains).not.toContain('*');
    }
  });
});

describe('compileRows', () => {
  it('normalizes matchers and serializes defaults + preset overrides', () => {
    const entry = {
      ...base,
      match: { desktop_ids: ['Antigravity.desktop'], flatpak_ids: [], bundle_ids: [], binaries: ['/usr/bin/antigravity'] },
      defaults: { note: 'test note', working_dir: '~/Projects' },
      presets: { 'project-only': { summary: 'custom summary' } },
    };
    const { apps, matchers } = compileRows([entry]);
    expect(apps.length).toBe(1);
    const payload = JSON.parse(apps[0]!.payload_json);
    expect(payload.defaults.working_dir).toBe('~/Projects');
    expect(payload.presets['project-only'].summary).toBe('custom summary');

    const values = matchers.map((m) => `${m.kind}:${m.value}`).sort();
    expect(values).toContain('desktop_id:antigravity');
    expect(values).toContain('binary:antigravity');
    expect(matchers.every((m) => m.value === m.value.toLowerCase())).toBe(true);
  });
});

describe('loadCatalogEntries', () => {
  it('loads TOML files from catalog/apps/<letter>/<id>.toml', async () => {
    const dir = await mkdtemp(join(tmpdir(), 'catalog-test-'));
    try {
      await mkdir(join(dir, 'apps', 'a'), { recursive: true });
      await writeFile(
        join(dir, 'apps', 'a', 'antigravity.toml'),
        `id = "antigravity"\nname = "Antigravity"\ncategory = "ai-agent"\napp_type = "gui"\ntier = "curated"\n\n[match]\ndesktop_ids = ["antigravity"]\n`,
      );
      const entries = await loadCatalogEntries(dir);
      expect(entries.length).toBe(1);
      expect(validateEntry(entries[0])).toEqual([]);
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  });
});