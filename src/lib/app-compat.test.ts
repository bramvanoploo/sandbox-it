import { describe, expect, it } from 'vitest';

import {
  degradedCapabilities,
  ownFileConflict,
  protectedOwnPaths,
  requiredCapabilities,
} from './app-compat';
import type { AppProfile, CapabilitiesConfig, FilesystemPathEntry } from '$lib/types/profile';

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
      chromiumProxyHint: false,
    },
    launcher: { installed: false },
    prompts: {
      enabled: false,
      network: false,
      filesystem: false,
      mutedNetwork: [],
      mutedFilesystem: [],
      alwaysAllowedNetwork: [],
      alwaysAllowedFilesystem: [],
    },
    sandbox: {
      capabilities: opts.caps ?? caps(),
      network: { allowedDomains: [], deniedDomains: [] },
      filesystem: { denyRead: [], allowWrite: [], denyWrite: [] },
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