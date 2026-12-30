import { beforeEach, describe, expect, it, vi } from 'vitest';

const { saveProfile, getProfile } = vi.hoisted(() => ({
  saveProfile: vi.fn(),
  getProfile: vi.fn(),
}));
vi.mock('$lib/api/profiles', () => ({ profilesApi: { saveProfile, getProfile } }));

import { appendPathEntry, cloneProfile, mergeThreeWay, persistProfile, saveBackends, saveExpertMode, splitCommandArgs, withFileTelemetry } from './profile-edit';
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
    getProfile.mockReset();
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

  it('mergeThreeWay keeps concurrent changes the caller did not make', () => {
    const base = sampleProfile();
    const mutated = cloneProfile(base);
    mutated.sandbox.filesystem.allowWrite = ['~/work'];
    const fresh = cloneProfile(base);
    fresh.sandbox.network.allowedDomains = ['api.example.com:443']; // concurrent Activity grant
    const merged = mergeThreeWay(base, mutated, fresh);
    expect(merged.sandbox.filesystem.allowWrite).toEqual(['~/work']);
    expect(merged.sandbox.network.allowedDomains).toEqual(['api.example.com:443']);
    // Untouched fields come from fresh, not from the stale base.
    fresh.name = 'Renamed elsewhere';
    expect(mergeThreeWay(base, mutated, fresh).name).toBe('Renamed elsewhere');
  });

  it('mergeThreeWay set-merges array leaves so concurrent additions survive', () => {
    const base = sampleProfile();
    const mutated = cloneProfile(base);
    mutated.sandbox.filesystem.allowWrite = ['~/work', '~/added']; // caller adds
    const fresh = cloneProfile(base);
    fresh.sandbox.filesystem.allowWrite = ['~/work', '~/granted']; // concurrent grant adds
    const merged = mergeThreeWay(base, mutated, fresh);
    expect(merged.sandbox.filesystem.allowWrite).toEqual(['~/work', '~/granted', '~/added']);
  });

  it('mergeThreeWay applies caller deletions to arrays and keeps concurrent additions', () => {
    const base = sampleProfile();
    base.sandbox.filesystem.allowWrite = ['~/keep', '~/drop'];
    const mutated = cloneProfile(base);
    mutated.sandbox.filesystem.allowWrite = ['~/keep']; // caller drops ~/drop
    const fresh = cloneProfile(base);
    fresh.sandbox.filesystem.allowWrite = ['~/keep', '~/drop', '~/granted']; // grant adds
    const merged = mergeThreeWay(base, mutated, fresh);
    expect(merged.sandbox.filesystem.allowWrite).toEqual(['~/keep', '~/granted']);
  });

  it('persistProfile with a base merges onto the fresh profile instead of overwriting', async () => {
    const base = sampleProfile();
    const mutated = cloneProfile(base);
    mutated.sandbox.filesystem.allowWrite = ['~/work'];
    const fresh = cloneProfile(base);
    fresh.sandbox.network.allowedDomains = ['api.example.com:443'];
    getProfile.mockResolvedValue(fresh);
    await persistProfile(mutated, undefined, base);
    const saved = saveProfile.mock.calls[0][0] as AppProfile;
    expect(saved.sandbox.filesystem.allowWrite).toEqual(['~/work']);
    expect(saved.sandbox.network.allowedDomains).toEqual(['api.example.com:443']);
  });

  it('persistProfile propagates save errors instead of retrying with the stale clone', async () => {
    const base = sampleProfile();
    const mutated = cloneProfile(base);
    mutated.name = 'Edited';
    getProfile.mockResolvedValue(cloneProfile(base));
    saveProfile.mockRejectedValueOnce(new Error('disk full'));
    await expect(persistProfile(mutated, undefined, base)).rejects.toThrow('disk full');
    expect(saveProfile).toHaveBeenCalledTimes(1);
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