import { describe, expect, it } from 'bun:test';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

const ROOT = join(import.meta.dir, '..');

function extract(relPath: string, pattern: RegExp, label: string): string {
  const src = readFileSync(join(ROOT, relPath), 'utf8');
  const match = src.match(pattern);
  expect(match?.[1], `missing ${label} in ${relPath}`).toBeTruthy();
  return match![1];
}

describe('sandbox-runtime version pin consistency', () => {
  it('all CI workflows, AUR packaging, and docs pin the same version', () => {
    const pins: Record<string, string> = {
      'test.yml': extract('.github/workflows/test.yml', /RUNTIME_VERSION:\s*'([^']+)'/, 'RUNTIME_VERSION'),
      'release.yml': extract('.github/workflows/release.yml', /RUNTIME_VERSION:\s*'([^']+)'/, 'RUNTIME_VERSION'),
      'optional-macos26.yml': extract(
        '.github/workflows/optional-macos26.yml',
        /RUNTIME_VERSION:\s*'([^']+)'/,
        'RUNTIME_VERSION',
      ),
      'aur/PKGBUILD': extract('aur/PKGBUILD', /^_runtimever=(.+)$/m, '_runtimever'),
      'aur/.SRCINFO (github)': extract(
        'aur/.SRCINFO',
        /source = sandbox-runtime-([0-9]+\.[0-9]+\.[0-9]+(?:-[A-Za-z0-9.]+)?)\.tar\.gz/,
        'github source tarball',
      ),
      'aur/.SRCINFO (npm)': extract(
        'aur/.SRCINFO',
        /source = bramvanoploo-sandbox-runtime-([0-9]+\.[0-9]+\.[0-9]+(?:-[A-Za-z0-9.]+)?)\.tgz/,
        'npm source tarball',
      ),
      'docs/aur.md': extract('docs/aur.md', /pinned to tag `v([^`]+)`/, 'pinned tag'),
      'docs/macos-only-work.md': extract('docs/macos-only-work.md', /"version":"([^"]+)"/, 'embedded version'),
    };

    const expected = pins['test.yml'];
    for (const [source, version] of Object.entries(pins)) {
      expect(version, `${source} disagrees with test.yml (${expected})`).toBe(expected);
    }
  });
});
