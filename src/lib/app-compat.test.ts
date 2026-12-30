import { describe, expect, it } from 'vitest';

import {
  degradedCapabilities,
  hasReadAccess,
  ownFileConflict,
  protectedOwnPaths,
  requiredCapabilities,
} from './app-compat';
import type { AppProfile, CapabilitiesConfig, FilesystemConfig, FilesystemPathEntry } from '$lib/types/profile';

function caps(overrides: Partial<CapabilitiesConfig> = {}): CapabilitiesConfig {
  return {
    display: true,
    gpu: true,
    audioPlayback: true,
    audioCapture: true,
    videoCapture: true,
    desktopPortals: true,
    clipboard: true,
    pty: true,
    ...overrides,
  };
}

function profile(opts: {
  appType?: AppProfile['appType'];
  command?: string;
  caps?: CapabilitiesConfig;
  ownDataDirs?: string[];
  ownDataDirsResolved?: string[];
  workingDir?: string | null;
  fs?: Partial<FilesystemConfig>;
} = {}): AppProfile {
  return {
    schemaVersion: 1,
    id: 'app',
    name: 'App',
    appType: opts.appType ?? 'gui',
    category: 'cli-tool',
    presetId: 'strict',
    customized: false,
    ownDataDirs: opts.ownDataDirs,
    ownDataDirsResolved: opts.ownDataDirsResolved,
    target: {
      command: opts.command ?? '/usr/bin/app',
      parameters: [],
      args: [],
      workingDir: opts.workingDir ?? null,
      chromiumProxyHint: false,
    },
    launcher: { installed: false },
    sandbox: {
      capabilities: opts.caps ?? caps(),
      network: { allowedDomains: [], deniedDomains: [] },
      filesystem: { denyRead: [], allowWrite: [], denyWrite: [], ...opts.fs },
    },
  };
}

describe('requiredCapabilities', () => {
  it('gui requires display', () => {
    expect(requiredCapabilities(profile({ appType: 'gui' })).map((r) => r.key)).toEqual(['display']);
  });

  it('tui requires pty', () => {
    expect(requiredCapabilities(profile({ appType: 'tui' })).map((r) => r.key)).toEqual(['pty']);
  });

  it('cli requires pty', () => {
    expect(requiredCapabilities(profile({ appType: 'cli' })).map((r) => r.key)).toEqual(['pty']);
  });
});

describe('degradedCapabilities', () => {
  it('lists only the degrade keys that are currently off', () => {
    const off = degradedCapabilities(profile({ caps: caps({ gpu: false, clipboard: false }) }));
    expect(off.map((d) => d.key).sort()).toEqual(['clipboard', 'gpu']);
  });

  it('all-on yields no degradations', () => {
    expect(degradedCapabilities(profile())).toEqual([]);
  });
});

describe('protectedOwnPaths', () => {
  it('a binary path yields its directory', () => {
    expect(protectedOwnPaths(profile({ command: '/usr/bin/foo' }))).toContain('/usr/bin');
  });

  it('a macOS bundle yields the bundle root', () => {
    expect(
      protectedOwnPaths(profile({ command: '/Applications/Foo.app/Contents/MacOS/Foo' })),
    ).toContain('/Applications/Foo.app');
  });

  it('a bare command yields no binary dir, only own dirs', () => {
    expect(protectedOwnPaths(profile({ command: 'foo', ownDataDirs: ['~/.config/App'] }))).toEqual([
      '~/.config/App',
    ]);
  });

  it('includes ownDataDirs', () => {
    expect(protectedOwnPaths(profile({ ownDataDirs: ['~/.config/App'] }))).toContain('~/.config/App');
  });

  it('a command that is itself a .app bundle yields the bundle', () => {
    expect(protectedOwnPaths(profile({ command: '/Applications/Foo.app' }))).toEqual(['/Applications/Foo.app']);
  });
});

describe('ownFileConflict', () => {
  it('denyRead of home covers an own config dir', () => {
    expect(ownFileConflict(profile({ ownDataDirs: ['~/.config/App'] }), 'denyRead', '~')).not.toBeNull();
  });

  it('denyRead of /usr covers the binary dir', () => {
    expect(ownFileConflict(profile({ command: '/usr/bin/foo' }), 'denyRead', '/usr')).not.toBeNull();
  });

  it('denyWrite covering an own dir conflicts', () => {
    expect(ownFileConflict(profile({ ownDataDirs: ['~/.config/App'] }), 'denyWrite', '~/.config')).not.toBeNull();
  });

  it('an absolute deny matching a resolved own dir conflicts', () => {
    const p = profile({
      ownDataDirs: ['~/.config/App'],
      ownDataDirsResolved: ['/home/u/.config/App'],
    });
    expect(ownFileConflict(p, 'denyWrite', '/home/u/.config/App')).not.toBeNull();
    expect(ownFileConflict(p, 'denyRead', '/home/u/.config/App')).not.toBeNull();
  });

  it('an unrelated denyRead is allowed', () => {
    expect(ownFileConflict(profile({ ownDataDirs: ['~/.config/App'] }), 'denyRead', '/var/log')).toBeNull();
  });

  it('a glob deny is not proven (allowed)', () => {
    expect(ownFileConflict(profile({ ownDataDirs: ['~/.config/App'] }), 'denyRead', '~/.config/*')).toBeNull();
  });

  it('bracket and brace globs are not proven (allowed)', () => {
    expect(ownFileConflict(profile({ ownDataDirs: ['~/.config/App'] }), 'denyRead', '~/.config/[Aa]pp')).toBeNull();
    expect(ownFileConflict(profile({ ownDataDirs: ['~/.config/App'] }), 'denyRead', '~/.config/{App,x}')).toBeNull();
  });

  it('denyWrite on the binary dir is not a conflict (read-only by design)', () => {
    expect(ownFileConflict(profile({ command: '/usr/bin/foo' }), 'denyWrite', '/usr')).toBeNull();
  });
});

describe('hasReadAccess', () => {
  const fs = (overrides: Partial<FilesystemConfig> = {}): Partial<FilesystemConfig> => ({
    denyRead: [],
    allowWrite: [],
    denyWrite: [],
    ...overrides,
  });

  it('a path outside every deny rule is readable', () => {
    expect(hasReadAccess(profile(), '/etc/hosts')).toBe(true);
  });

  it('a path under a denyRead entry is hidden', () => {
    const p = profile({ fs: fs({ denyRead: ['/home/u/.ssh'] }) });
    expect(hasReadAccess(p, '/home/u/.ssh/id_rsa')).toBe(false);
  });

  it('an exact denyRead entry hides the path itself', () => {
    const p = profile({ fs: fs({ denyRead: ['/home/u/secret'] }) });
    expect(hasReadAccess(p, '/home/u/secret')).toBe(false);
  });

  it('an allowRead carve-out inside denyRead restores read access', () => {
    const p = profile({
      fs: fs({ denyRead: ['/home/u/.ssh'], allowRead: ['/home/u/.ssh/id_rsa'] }),
    });
    expect(hasReadAccess(p, '/home/u/.ssh/id_rsa')).toBe(true);
  });

  it('a sibling that only shares a string prefix is not covered', () => {
    const p = profile({ fs: fs({ denyRead: ['/home/u/.ssh'] }) });
    expect(hasReadAccess(p, '/home/u/.sshkeys')).toBe(true);
  });

  it('a trailing slash on the rule does not defeat coverage', () => {
    const p = profile({ fs: fs({ denyRead: ['/home/u/.ssh/'] }) });
    expect(hasReadAccess(p, '/home/u/.ssh/id_rsa')).toBe(false);
  });

  it('a glob deny entry is not proven hidden (readable)', () => {
    const p = profile({ fs: fs({ denyRead: ['/home/u/.config/*/secrets'] }) });
    expect(hasReadAccess(p, '/home/u/.config/app/secrets')).toBe(true);
  });

  it('with filesystem protection off everything is readable', () => {
    const p = profile({ fs: fs({ disabled: true, denyRead: ['/home/u/.ssh'] }) });
    expect(hasReadAccess(p, '/home/u/.ssh/id_rsa')).toBe(true);
  });

  it('a tilde deny entry hides a target under home', () => {
    const p = profile({ fs: fs({ denyRead: ['~/.ssh'] }) });
    expect(hasReadAccess(p, '/home/u/.ssh/id_rsa')).toBe(false);
    expect(hasReadAccess(p, '/home/u/.ssh')).toBe(false);
  });

  it('a tilde deny entry covers nested segments', () => {
    const p = profile({ fs: fs({ denyRead: ['~/foo/bar'] }) });
    expect(hasReadAccess(p, '/home/u/foo/bar/baz')).toBe(false);
  });

  it('a tilde deny entry does not cover a sibling prefix', () => {
    const p = profile({ fs: fs({ denyRead: ['~/.ssh'] }) });
    expect(hasReadAccess(p, '/home/u/.sshkeys')).toBe(true);
  });

  it('a tilde allowRead carve-out restores read access inside a bare ~ deny', () => {
    const p = profile({ fs: fs({ denyRead: ['~'], allowRead: ['~/secret'] }) });
    expect(hasReadAccess(p, '/home/u/secret')).toBe(true);
    expect(hasReadAccess(p, '/home/u/other')).toBe(false);
  });

  it('a tilde glob deny entry is not proven hidden (readable)', () => {
    const p = profile({ fs: fs({ denyRead: ['~/foo/*'] }) });
    expect(hasReadAccess(p, '/home/u/foo/secret')).toBe(true);
  });

  it('a tilde allowRead entry under the covering tilde deny restores read access', () => {
    const p = profile({ fs: fs({ denyRead: ['~/.ssh'], allowRead: ['~/.ssh/id_rsa'] }) });
    expect(hasReadAccess(p, '/home/u/.ssh/id_rsa')).toBe(true);
  });

  it('a tilde allowRead entry outside the covering deny does not restore read access', () => {
    // Suffix matching alone would claim `/home/u/.ssh/foo` is restored by
    // `~/foo`; containment under the covering deny entry is required.
    const p = profile({ fs: fs({ denyRead: ['~/.ssh'], allowRead: ['~/foo'] }) });
    expect(hasReadAccess(p, '/home/u/.ssh/foo')).toBe(false);
  });

  it('an absolute allowRead carve-out restores read access under a bare ~ deny', () => {
    const p = profile({ fs: fs({ denyRead: ['~'], allowRead: ['/home/u/secret'] }) });
    expect(hasReadAccess(p, '/home/u/secret')).toBe(true);
    expect(hasReadAccess(p, '/home/u/other')).toBe(false);
  });

  it('a relative deny entry resolves against an absolute workingDir', () => {
    const p = profile({
      workingDir: '/home/u/proj',
      fs: fs({ denyRead: ['.env'] }),
    });
    expect(hasReadAccess(p, '/home/u/proj/.env')).toBe(false);
    expect(hasReadAccess(p, '/home/u/other/.env')).toBe(true);
  });

  it('a relative deny entry is unproven without an absolute workingDir', () => {
    expect(hasReadAccess(profile({ fs: fs({ denyRead: ['.env'] }) }), '/home/u/proj/.env')).toBe(true);
    expect(
      hasReadAccess(
        profile({ workingDir: '~/proj', fs: fs({ denyRead: ['.env'] }) }),
        '/home/u/proj/.env',
      ),
    ).toBe(true);
  });

  it('a relative allowRead entry resolves against an absolute workingDir', () => {
    const p = profile({
      workingDir: '/home/u/proj',
      fs: fs({ denyRead: ['.env'], allowRead: ['.env'] }),
    });
    expect(hasReadAccess(p, '/home/u/proj/.env')).toBe(true);
  });
});
