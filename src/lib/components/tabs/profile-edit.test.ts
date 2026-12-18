import { beforeEach, describe, expect, it, vi } from 'vitest';

const { saveProfile } = vi.hoisted(() => ({ saveProfile: vi.fn() }));
vi.mock('$lib/api/profiles', () => ({ profilesApi: { saveProfile } }));

import { persistProfile, saveExpertMode } from './profile-edit';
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
});