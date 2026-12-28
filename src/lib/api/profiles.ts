import { invoke } from '@tauri-apps/api/core';
import type {
  AppCategory,
  AppProfile,
  AppType,
  CategoryDefinition,
  CommandParameter,
  CreateProfileInput,
  SandboxRuntimeConfig,
} from '$lib/types/profile';

export function serializeParameters(params: CommandParameter[]): string[] {
  const args: string[] = [];
  for (const param of params) {
    const flag = param.flag.trim();
    if (!flag) continue;
    args.push(flag);
    const val = param.value?.trim();
    if (val) {
      args.push(val);
    }
  }
  return args;
}

export interface ProfileList {
  profiles: AppProfile[];
  /** Files quarantined as `<name>.json.invalid` because they did not parse. */
  warnings: string[];
}

export const profilesApi = {
  listCategories: (): Promise<CategoryDefinition[]> => invoke('list_categories'),
  listProfiles: (): Promise<ProfileList> => invoke('list_profiles'),
  getProfile: (id: string): Promise<AppProfile> => invoke('get_profile', { id }),
  createFromPreset: (input: CreateProfileInput): Promise<AppProfile> =>
    invoke('create_profile_from_preset', { input }),
  saveProfile: (profile: AppProfile): Promise<AppProfile> =>
    invoke('save_profile', { profile }),
  applyPreset: (id: string, category: AppCategory, presetId: string): Promise<AppProfile> =>
    invoke('apply_preset_to_profile', { id, category, presetId }),
  deleteProfile: (id: string): Promise<void> => invoke('delete_profile', { id }),
  presetBaseline: (
    category: AppCategory,
    presetId: string,
    appType: AppType,
    workingDir?: string | null,
  ): Promise<SandboxRuntimeConfig> =>
    invoke('get_preset_baseline', { category, presetId, appType, workingDir: workingDir ?? null }),
  applyCustomPreset: (id: string, presetId: string): Promise<AppProfile> =>
    invoke('apply_custom_preset_to_profile', { id, presetId }),
};
