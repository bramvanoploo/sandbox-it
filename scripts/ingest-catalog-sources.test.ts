import { describe, expect, it } from 'bun:test';
import {
  dedupeAndFilter,
  normalizeCasks,
  normalizeFlathub,
  normalizeFormulae,
  normalizeMacports,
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
      new Set(),
    );
    expect(out.map((c) => c.id)).toEqual(['other']);
  });

  it('drops candidates whose slug id equals a curated id even when matchers differ', () => {
    const out = dedupeAndFilter(
      [{ id: 'helix', name: 'Helix', summary: '', source: 'formula', binary: 'helix' }],
      new Set(['hx']),
      new Set(['helix']),
    );
    expect(out).toHaveLength(0);
  });

  it('keeps one candidate per slug id when distinct matchers slug alike', () => {
    const out = dedupeAndFilter(
      [
        { id: 'foo-bar', name: 'foo', summary: '', source: 'formula', binary: 'foo.bar' },
        { id: 'foo-bar', name: 'foo', summary: 'GUI', source: 'cask', binary: 'foo-bar' },
      ],
      new Set(),
      new Set(),
    );
    expect(out).toHaveLength(1);
    expect(out[0].source).toBe('cask');
  });

  it('cask wins over formula for the same token', () => {
    const out = dedupeAndFilter(
      [
        { id: 'ffmpeg', name: 'ffmpeg', summary: '', source: 'formula', binary: 'ffmpeg' },
        { id: 'ffmpeg', name: 'ffmpeg', summary: 'GUI player', source: 'cask', binary: 'ffmpeg' },
      ],
      new Set(),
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
      new Set(),
    );
    expect(out).toHaveLength(1);
    expect(out[0].summary).toBe('');
  });
});

describe('normalizeMacports', () => {
  it('maps app-like ports to binary candidates', () => {
    expect(normalizeMacports([{ name: 'wget', description: 'Tool for retrieval' }])).toEqual([
      { id: 'wget', name: 'wget', summary: 'Tool for retrieval', source: 'macports', binary: 'wget' },
    ]);
  });

  it('keeps libreoffice despite the lib prefix', () => {
    expect(normalizeMacports([{ name: 'libreoffice', description: 'office suite' }]).map((c) => c.binary)).toEqual(['libreoffice']);
  });

  it('drops language modules, versioned toolchains, and dev shims', () => {
    expect(
      normalizeMacports([
        { name: 'py311-requests', description: 'lib' },
        { name: 'php86-redis', description: 'lib' },
        { name: 'node18-foo', description: 'lib' },
        { name: 'p5-foo', description: 'lib' },
        { name: 'libpng', description: 'lib' },
        { name: 'clang-17', description: 'tool' },
        { name: 'rust-select', description: 'shim' },
        { name: 'foo-devel', description: 'dev' },
      ]),
    ).toEqual([]);
  });

  it('skips entries without a name', () => {
    expect(normalizeMacports([{ description: 'x' }, null])).toEqual([]);
  });
});