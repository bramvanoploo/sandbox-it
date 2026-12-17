import { describe, expect, it } from 'bun:test';
import { mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateEntry } from './build-catalog';
import type { Candidate } from './ingest-catalog-sources';
import {
  addSeen,
  assembleEntry,
  checkIncrementalCollision,
  classifyBatch,
  entryToToml,
  parseBatchResponse,
  validateCandidate,
} from './classify-catalog';

const flathubCandidate: Candidate = {
  id: 'org-gimp-gimp',
  name: 'GIMP',
  summary: 'image editor',
  source: 'flathub',
  flatpakId: 'org.gimp.GIMP',
};
const formulaCandidate: Candidate = {
  id: 'ffmpeg',
  name: 'ffmpeg',
  summary: 'video tool',
  source: 'formula',
  binary: 'ffmpeg',
};

describe('parseBatchResponse', () => {
  it('strips code fences', () => {
    expect(parseBatchResponse('```json\n[{"id":"a","category":"cli-tool","app_type":"cli"}]\n```')).toEqual([
      { id: 'a', category: 'cli-tool', app_type: 'cli' },
    ]);
  });

  it('accepts a bare object', () => {
    expect(parseBatchResponse('{"id":"a","category":"cli-tool","app_type":"cli"}')).toHaveLength(1);
  });

  it('throws on unparsable output', () => {
    expect(() => parseBatchResponse('sorry, I cannot help')).toThrow();
  });
});

describe('assembleEntry', () => {
  it('produces a valid generated entry with flatpak matcher', () => {
    const entry = assembleEntry(flathubCandidate, {
      id: flathubCandidate.id,
      category: 'desktop-utility',
      app_type: 'gui',
    });
    expect(validateEntry(entry)).toEqual([]);
    expect(entry.tier).toBe('generated');
    expect(entry.match).toEqual({ flatpak_ids: ['org.gimp.GIMP'] });
  });

  it('produces a valid generated entry with binary matcher and defaults', () => {
    const entry = assembleEntry(formulaCandidate, {
      id: 'ffmpeg',
      category: 'cli-tool',
      app_type: 'cli',
      defaults: { working_dir: '~/Projects' },
    });
    expect(validateEntry(entry)).toEqual([]);
    expect(entry.match).toEqual({ binaries: ['ffmpeg'] });
  });
});

describe('entryToToml', () => {
  it('round-trips through a TOML import', async () => {
    const dir = mkdtempSync(join(tmpdir(), 'catalog-toml-'));
    const entry = assembleEntry(formulaCandidate, {
      id: 'ffmpeg',
      category: 'cli-tool',
      app_type: 'cli',
      defaults: { working_dir: '~/Projects' },
    });
    const tomlPath = join(dir, 'ffmpeg.toml');
    writeFileSync(tomlPath, entryToToml(entry));
    const mod = (await import(pathToFileURL(tomlPath).href, { with: { type: 'toml' } })) as {
      default: Record<string, unknown>;
    };
    expect(validateEntry(mod.default)).toEqual([]);
    expect((mod.default.defaults as Record<string, unknown>).working_dir).toBe('~/Projects');
  });
});

describe('collision handling', () => {
  it('flags a duplicate matcher key', () => {
    const seen = new Map([['binary:ffmpeg', 'other']]);
    const entry = assembleEntry(formulaCandidate, { id: 'ffmpeg', category: 'cli-tool', app_type: 'cli' });
    expect(checkIncrementalCollision(entry, seen)).toContain('binary:ffmpeg');
  });

  it('passes a clean entry', () => {
    const entry = assembleEntry(flathubCandidate, { id: 'org-gimp-gimp', category: 'desktop-utility', app_type: 'gui' });
    expect(checkIncrementalCollision(entry, new Map())).toBeNull();
  });

  it('addSeen records normalized matcher keys', () => {
    const seen = new Map<string, string>();
    addSeen(assembleEntry(flathubCandidate, { id: 'org-gimp-gimp', category: 'desktop-utility', app_type: 'gui' }), seen);
    expect(seen.get('flatpak_id:org.gimp.gimp')).toBe('org-gimp-gimp');
  });
});

describe('validateCandidate', () => {
  it('passes schema, collision and runtime gate for a valid entry', () => {
    const entry = assembleEntry(flathubCandidate, {
      id: 'org-gimp-gimp',
      category: 'desktop-utility',
      app_type: 'gui',
    });
    expect(validateCandidate(entry, new Map())).toEqual([]);
  });
});

describe('classifyBatch', () => {
  it('accepts a valid batch and records seen keys', async () => {
    const seen = new Map<string, string>();
    const callLLM = async () =>
      JSON.stringify([
        { id: 'org-gimp-gimp', category: 'desktop-utility', app_type: 'gui' },
        { id: 'ffmpeg', category: 'cli-tool', app_type: 'cli' },
      ]);
    const results = await classifyBatch([flathubCandidate, formulaCandidate], callLLM, seen);
    expect(results.map((r) => r.status)).toEqual(['accepted', 'accepted']);
    expect(seen.has('flatpak_id:org.gimp.gimp')).toBe(true);
    expect(seen.has('binary:ffmpeg')).toBe(true);
  });

  it('retries once with validation errors echoed, then accepts', async () => {
    let calls = 0;
    let retrySystem = '';
    const callLLM = async (system: string, _user: string) => {
      calls++;
      if (calls === 1) {
        return JSON.stringify([{ id: 'ffmpeg', category: 'cooking', app_type: 'gui' }]);
      }
      retrySystem = system;
      return JSON.stringify([{ id: 'ffmpeg', category: 'cli-tool', app_type: 'cli' }]);
    };
    const results = await classifyBatch([formulaCandidate], callLLM, new Map());
    expect(results[0].status).toBe('accepted');
    expect(calls).toBe(2);
    expect(retrySystem).toContain('category');
  });

  it('quarantines when the retry is still invalid', async () => {
    let calls = 0;
    const callLLM = async () => {
      calls++;
      return JSON.stringify([{ id: 'ffmpeg', category: 'cooking', app_type: 'gui' }]);
    };
    const results = await classifyBatch([formulaCandidate], callLLM, new Map());
    expect(results[0].status).toBe('quarantined');
    expect(results[0].errors?.length).toBeGreaterThan(0);
    expect(calls).toBe(2);
  });

  it('quarantines the whole batch on unparsable output', async () => {
    const callLLM = async () => 'sorry, I cannot help';
    const results = await classifyBatch([flathubCandidate, formulaCandidate], callLLM, new Map());
    expect(results.every((r) => r.status === 'quarantined')).toBe(true);
  });
});