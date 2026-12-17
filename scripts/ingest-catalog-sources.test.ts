import { describe, expect, it } from 'bun:test';
import {
  dedupeAndFilter,
  normalizeCasks,
  normalizeFlathub,
  normalizeFormulae,
  slugify,
} from './ingest-catalog-sources';

describe('slugify', () => {
  it('slugs flatpak ids', () => {
    expect(slugify('org.gimp.GIMP')).toBe('org-gimp-gimp');
  });

  it('collapses and trims separators', () => {
    expect(slugify('  FFmpeg -- CLI!! ')).toBe('ffmpeg-cli');
  });
});

describe('normalizeFlathub', () => {
  it('derives name from id without appstream', () => {
    expect(normalizeFlathub('org.gimp.GIMP')).toEqual({
      id: 'org-gimp-gimp',
      name: 'GIMP',
      summary: '',
      source: 'flathub',
      flatpakId: 'org.gimp.GIMP',
    });
  });

  it('prefers appstream metadata', () => {
    const c = normalizeFlathub('org.gimp.GIMP', {
      name: 'GNU Image Manipulation Program',
      summary: 'High-end image creation',
    });
    expect(c.name).toBe('GNU Image Manipulation Program');
    expect(c.summary).toBe('High-end image creation');
  });
});

describe('normalizeFormulae / normalizeCasks', () => {
  it('maps formulae to binary candidates', () => {
    expect(normalizeFormulae([{ name: 'wget', desc: 'Tool for retrieval' }])).toEqual([
      { id: 'wget', name: 'wget', summary: 'Tool for retrieval', source: 'formula', binary: 'wget' },
    ]);
  });

  it('skips malformed entries', () => {
    expect(normalizeFormulae([null, { desc: 'x' }, { name: 'ok' }])).toEqual([
      { id: 'ok', name: 'ok', summary: '', source: 'formula', binary: 'ok' },
    ]);
  });

  it('maps casks by token', () => {
    expect(normalizeCasks([{ token: 'firefox', name: 'Firefox' }])).toEqual([
      { id: 'firefox', name: 'Firefox', summary: '', source: 'cask', binary: 'firefox' },
    ]);
  });
});

describe('dedupeAndFilter', () => {
  it('drops candidates colliding with curated matchers', () => {
    const curated = new Set(['firefox', 'org.mozilla.firefox']);
    const out = dedupeAndFilter(
      [
        { id: 'firefox', name: 'Firefox', summary: '', source: 'cask', binary: 'firefox' },
        { id: 'org-mozilla-firefox', name: 'Firefox', summary: '', source: 'flathub', flatpakId: 'org.mozilla.firefox' },
        { id: 'other', name: 'Other', summary: '', source: 'formula', binary: 'other' },
      ],
      curated,
    );
    expect(out.map((c) => c.id)).toEqual(['other']);
  });

  it('cask wins over formula for the same token', () => {
    const out = dedupeAndFilter(
      [
        { id: 'ffmpeg', name: 'ffmpeg', summary: '', source: 'formula', binary: 'ffmpeg' },
        { id: 'ffmpeg', name: 'ffmpeg', summary: 'GUI player', source: 'cask', binary: 'ffmpeg' },
      ],
      new Set(),
    );
    expect(out).toHaveLength(1);
    expect(out[0].source).toBe('cask');
  });

  it('dedupes within a source, keeping the first', () => {
    const out = dedupeAndFilter(
      [
        { id: 'wget', name: 'wget', summary: '', source: 'formula', binary: 'wget' },
        { id: 'wget', name: 'wget', summary: 'dup', source: 'formula', binary: 'wget' },
      ],
      new Set(),
    );
    expect(out).toHaveLength(1);
    expect(out[0].summary).toBe('');
  });
});