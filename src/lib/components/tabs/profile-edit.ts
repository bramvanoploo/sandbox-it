import { profilesApi } from '$lib/api/profiles';
import { diffSandbox, ownDirsOf, resetField } from '$lib/preset-diff';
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
  return jsonClone(profile);
}

function isPlainObject(v: unknown): v is Record<string, unknown> {
  return typeof v === 'object' && v !== null && !Array.isArray(v);
}

function jsonClone<T>(v: T): T {
  return JSON.parse(JSON.stringify(v)) as T;
}

const jsonEqual = (a: unknown, b: unknown): boolean => JSON.stringify(a) === JSON.stringify(b);

/** Set-merge for array leaves: concurrent additions in `fresh` the caller never
 * deleted survive, caller deletions apply, caller additions append. Order
 * follows `fresh`; entries compare by JSON equality.
 * shortcut: entries merge as whole-entry sets, so a concurrent edit to a
 * different field of the same object entry duplicates it; upgrade to a
 * field-level merge if object-entry conflicts become real. */
function mergeArrayLeaves(base: unknown[], mutated: unknown[], fresh: unknown[]): unknown[] {
  const inList = (v: unknown, list: unknown[]) => list.some((e) => jsonEqual(e, v));
  const out = fresh.filter((e) => !inList(e, base) || inList(e, mutated));
  for (const e of mutated) {
    if (!inList(e, base) && !inList(e, out)) out.push(e);
  }
  return out;
}

/** Three-way merge: apply only the leaf changes `mutated` made vs `base` onto
 * `fresh` (re-read from disk), so a concurrent edit — e.g. an Activity grant —
 * is not clobbered by a stale editor clone. Array leaves are set-merged; other
 * primitives are leaves. */
export function mergeThreeWay<T>(base: T, mutated: T, fresh: T): T {
  if (jsonEqual(mutated, base)) return jsonClone(fresh);
  if (isPlainObject(base) && isPlainObject(mutated) && isPlainObject(fresh)) {
    const out: Record<string, unknown> = { ...fresh };
    for (const key of new Set([...Object.keys(base), ...Object.keys(mutated)])) {
      if (!(key in mutated)) {
        delete out[key]; // field deleted by the caller
      } else if (!jsonEqual(mutated[key], base[key])) {
        out[key] = mergeThreeWay(base[key], mutated[key], fresh[key]);
      }
    }
    return out as T;
  }
  if (Array.isArray(base) && Array.isArray(mutated) && Array.isArray(fresh)) {
    return mergeArrayLeaves(base, mutated, fresh) as T;
  }
  return jsonClone(mutated);
}

/** Policy edits: mark the profile customized so preset switching warns about replacing them.
 * `customizedOverride` lets callers recompute the flag from a field-level diff (e.g. after reset).
 * When `base` (the profile the caller cloned from) is given, the edit is merged
 * onto a fresh read instead of overwriting concurrent changes. */
export async function persistProfile(
  mutated: AppProfile,
  customizedOverride?: boolean,
  base?: AppProfile,
): Promise<AppProfile> {
  if (base) {
    let merged: AppProfile;
    try {
      const fresh = await profilesApi.getProfile(mutated.id);
      merged = mergeThreeWay(base, mutated, fresh);
    } catch {
      // Fall through to saving the caller's clone if the fresh read fails.
      merged = mutated;
    }
    merged.customized = customizedOverride ?? true;
    return profilesApi.saveProfile(merged);
  }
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
    diffSandbox({
      sandbox: next.sandbox,
      baseline,
      inference: profile.inferenceServers,
      ownDataDirs: ownDirsOf(profile),
    }).size > 0,
    profile,
  );
}

/** File-telemetry toggle: clone and set `telemetry.filesystem` (deleting the
 * redundant default block when re-enabled); the caller persists. */
export function withFileTelemetry(profile: AppProfile, enabled: boolean): AppProfile {
  const next = cloneProfile(profile);
  if (enabled) {
    delete next.sandbox.telemetry;
  } else {
    next.sandbox.telemetry = { filesystem: false };
  }
  return next;
}

/** Split a command string into argv tokens with POSIX-like quoting and escaping. */
export function splitCommandArgs(input: string): string[] {
  const args: string[] = [];
  let current = '';
  let inToken = false;
  let quote: "'" | '"' | null = null;

  for (let i = 0; i < input.length; i++) {
    const ch = input[i];
    if (quote === "'") {
      if (ch === "'") {
        quote = null;
      } else {
        current += ch;
      }
      continue;
    }
    if (quote === '"') {
      if (ch === '"') {
        quote = null;
      } else if (ch === '\\') {
        const next = input[i + 1];
        if (next === undefined) {
          throw new Error('Trailing backslash in command.');
        }
        if (next === '"' || next === '\\' || next === '$' || next === '`') {
          current += next;
          i++;
        } else {
          current += ch;
        }
      } else {
        current += ch;
      }
      continue;
    }

    if (ch === "'" || ch === '"') {
      quote = ch;
      inToken = true;
    } else if (ch === '\\') {
      const next = input[i + 1];
      if (next === undefined) {
        throw new Error('Trailing backslash in command.');
      }
      current += next;
      inToken = true;
      i++;
    } else if (/\s/.test(ch)) {
      if (inToken) {
        args.push(current);
        current = '';
        inToken = false;
      }
    } else {
      current += ch;
      inToken = true;
    }
  }

  if (quote !== null) {
    throw new Error(`Unclosed ${quote === "'" ? 'single' : 'double'} quote in command.`);
  }
  if (inToken) {
    args.push(current);
  }
  return args;
}

/** Backend list edits: policy edits, so mark the profile customized. */
export async function saveBackends(profile: AppProfile, next: BackendDecl[]): Promise<AppProfile> {
  return persistProfile({ ...profile, backends: next }, undefined, profile);
}

/** UI-only toggle: never marks the profile customized. */
export async function saveExpertMode(profile: AppProfile, enabled: boolean): Promise<AppProfile> {
  const next = cloneProfile(profile);
  next.expertMode = enabled;
  return persistProfile(next, false, profile);
}