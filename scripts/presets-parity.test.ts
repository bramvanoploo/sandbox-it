import { expect, describe, it } from 'bun:test';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { PRESET_IDS, buildPresetConfig } from './build-catalog';

// Parse preset("id", ...) calls grouped by the preceding
// `id: AppCategory::<Variant>` in list_categories().
function rustPresetIds(): Record<string, string[]> {
  const src = readFileSync(
    join(import.meta.dir, '..', 'src-tauri', 'src', 'profiles', 'presets.rs'),
    'utf8',
  );
  const out: Record<string, string[]> = {};
  let current: string | null = null;
  let pendingPreset = false;
  for (const line of src.split('\n')) {
    const cat = line.match(/id: AppCategory::([A-Za-z]+)/);
    if (cat) {
      current = cat[1].replace(/([a-z])([A-Z])/g, '$1-$2').toLowerCase();
      out[current] = [];
      pendingPreset = false;
      continue;
    }
    if (/^\s*preset\(/.test(line)) {
      pendingPreset = true;
      continue;
    }
    if (pendingPreset) {
      const id = line.match(/^\s*"([^"]+)"/);
      if (id && current) out[current].push(id[1]);
      pendingPreset = false;
    }
  }
  return out;
}

describe('preset mirror parity', () => {
  it('TS PRESET_IDS match the Rust list_categories definitions', () => {
    const rust = rustPresetIds();
    expect(Object.keys(rust).sort()).toEqual(Object.keys(PRESET_IDS).sort());
    for (const [category, ids] of Object.entries(rust)) {
      expect(PRESET_IDS[category as keyof typeof PRESET_IDS]).toEqual(ids);
    }
  });

  it('every mirrored preset builds without throwing', () => {
    for (const [category, ids] of Object.entries(PRESET_IDS)) {
      for (const id of ids) {
        expect(() => buildPresetConfig(category as keyof typeof PRESET_IDS, id, 'gui', null)).not.toThrow();
      }
    }
  });
});
