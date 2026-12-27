import { beforeEach, describe, expect, it, vi } from 'vitest';

const { saveProfile } = vi.hoisted(() => ({ saveProfile: vi.fn() }));
vi.mock('$lib/api/profiles', () => ({ profilesApi: { saveProfile } }));

import { appendPathEntry, persistProfile, saveBackends, saveExpertMode, splitCommandArgs, withFileTelemetry } from './profile-edit';
import type { AppProfile } from '$lib/types/profile';

function sampleProfile(): AppProfile {
  return {
    schemaVersion: 1,
    id: 'app',
    name: 'App',
    appType: 'gui',
    category: 'cli-tool',
    presetId: 'strict',
    customized: false,
    target: { command: '/bin/true', parameters: [], args: [], chromiumProxyHint: false },
    launcher: { installed: false },
    sandbox: {
      network: { allowedDomains: [], deniedDomains: [] },
      filesystem: { denyRead: [], allowWrite: [], denyWrite: [] },
    },
  };
}

describe('profile edit helpers', () => {
  beforeEach(() => {
    saveProfile.mockReset();
    saveProfile.mockImplementation(async (profile) => profile);
  });

  it('saveExpertMode flips expertMode without marking the profile customized', async () => {
    const saved = await saveExpertMode(sampleProfile(), true);
    expect(saved.expertMode).toBe(true);
    expect(saved.customized).toBe(false);
    expect(saveProfile).toHaveBeenCalledTimes(1);
  });

  it('persistProfile marks the profile customized', async () => {
    const saved = await persistProfile(sampleProfile());
    expect(saved.customized).toBe(true);
  });

  it('persistProfile override clears customized when nothing differs', async () => {
    const saved = await persistProfile(sampleProfile(), false);
    expect(saved.customized).toBe(false);
  });

  it('saveBackends marks the profile customized and passes backends through', async () => {
    const next = [{ name: 'browse', command: ['browse', 'serve'] }];
    const saved = await saveBackends(sampleProfile(), next);
    expect(saved.customized).toBe(true);
    expect(saved.backends).toEqual(next);
  });

  it('withFileTelemetry sets false and clears back to undefined on true without mutating the original', () => {
    const original = sampleProfile();
    const disabled = withFileTelemetry(original, false);
    expect(disabled.sandbox.telemetry).toEqual({ filesystem: false });
    expect(original.sandbox.telemetry).toBeUndefined();

    const reenabled = withFileTelemetry(disabled, true);
    expect(reenabled.sandbox.telemetry).toBeUndefined();
    expect(disabled.sandbox.telemetry).toEqual({ filesystem: false });
  });

  it('appendPathEntry dedupes across entry forms', () => {
    const p = sampleProfile();
    p.sandbox.filesystem.denyRead = [{ path: '~/x', literal: true }];
    expect(appendPathEntry(p, 'denyRead', '~/x')).toBe(false);
    expect(p.sandbox.filesystem.denyRead).toHaveLength(1);
    expect(appendPathEntry(p, 'denyRead', '~/y')).toBe(true);
    expect(p.sandbox.filesystem.denyRead).toHaveLength(2);
    expect(p.sandbox.filesystem.denyRead[1]).toBe('~/y');
  });

  it('splitCommandArgs handles whitespace, quotes, escapes, and errors', () => {
    expect(splitCommandArgs('')).toEqual([]);
    expect(splitCommandArgs('   ')).toEqual([]);
    expect(splitCommandArgs('browse serve --port 8080')).toEqual([
      'browse',
      'serve',
      '--port',
      '8080',
    ]);
    expect(splitCommandArgs(`my-bin 'arg with spaces' "a \\"quoted\\" \\\\ path"`)).toEqual([
      'my-bin',
      'arg with spaces',
      'a "quoted" \\ path',
    ]);
    expect(splitCommandArgs('cmd foo\\ bar')).toEqual(['cmd', 'foo bar']);
    expect(splitCommandArgs('cmd foo\\ ')).toEqual(['cmd', 'foo ']);
    expect(() => splitCommandArgs(`cmd 'unclosed`)).toThrow(/single quote/i);
    expect(() => splitCommandArgs(`cmd "unclosed`)).toThrow(/double quote/i);
    expect(() => splitCommandArgs('cmd trailing\\')).toThrow(/backslash/i);
  });
});