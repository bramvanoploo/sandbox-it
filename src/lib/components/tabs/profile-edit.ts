import { profilesApi } from '$lib/api/profiles';
import { diffSandbox, resetField } from '$lib/preset-diff';
import type { SandboxFieldKey } from '$lib/preset-diff';
import type { AppProfile, BackendDecl, SandboxRuntimeConfig } from '$lib/types/profile';
import { entryPath } from '$lib/utils';

export type PathListField = 'allowWrite' | 'denyWrite' | 'denyRead' | 'allowRead';

/** Adds `path` as a plain entry unless a matching path already exists (either entry form). Returns false if it was already present. */
export function appendPathEntry(profile: AppProfile, field: PathListField, path: string): boolean {
  const list = profile.sandbox.filesystem[field] ?? [];
  if (list.some((entry) => entryPath(entry) === path)) return false;
  list.push(path);
  profile.sandbox.filesystem[field] = list;
  return true;
}

export function cloneProfile(profile: AppProfile): AppProfile {
  return JSON.parse(JSON.stringify(profile)) as AppProfile;
}

/** Policy edits: mark the profile customized so preset switching warns about replacing them.
 * `customizedOverride` lets callers recompute the flag from a field-level diff (e.g. after reset). */
export async function persistProfile(
  mutated: AppProfile,
  customizedOverride?: boolean,
): Promise<AppProfile> {
  mutated.customized = customizedOverride ?? true;
  return profilesApi.saveProfile(mutated);
}

/** Restores one sandbox field to its baseline and persists, recomputing `customized` from the diff. */
export async function resetSandboxField(
  profile: AppProfile,
  key: SandboxFieldKey,
  baseline: SandboxRuntimeConfig,
): Promise<AppProfile> {
  const next = cloneProfile(profile);
  resetField(next, key, baseline);
  return persistProfile(
    next,
    diffSandbox({ sandbox: next.sandbox, baseline, inference: profile.inferenceServers }).size > 0,
  );
}

/** File-telemetry toggle: clone and set `telemetry.filesystem`; the caller persists. */
export function withFileTelemetry(profile: AppProfile, enabled: boolean): AppProfile {
  const next = cloneProfile(profile);
  next.sandbox.telemetry = { filesystem: enabled };
  return next;
}

/** Backend list edits: policy edits, so mark the profile customized. */
export async function saveBackends(profile: AppProfile, next: BackendDecl[]): Promise<AppProfile> {
  return persistProfile({ ...profile, backends: next });
}

/** UI-only toggle: never marks the profile customized. */
export async function saveExpertMode(profile: AppProfile, enabled: boolean): Promise<AppProfile> {
  const next = cloneProfile(profile);
  next.expertMode = enabled;
  return profilesApi.saveProfile(next);
}