import { profilesApi } from '$lib/api/profiles';
import type { AppProfile } from '$lib/types/profile';

export function cloneProfile(profile: AppProfile): AppProfile {
  return JSON.parse(JSON.stringify(profile)) as AppProfile;
}

/** Policy edits: mark the profile customized so preset switching warns about replacing them. */
export async function persistProfile(mutated: AppProfile): Promise<AppProfile> {
  mutated.customized = true;
  return profilesApi.saveProfile(mutated);
}

/** UI-only toggle: never marks the profile customized. */
export async function saveExpertMode(profile: AppProfile, enabled: boolean): Promise<AppProfile> {
  const next = cloneProfile(profile);
  next.expertMode = enabled;
  return profilesApi.saveProfile(next);
}