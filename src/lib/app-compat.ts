import { entryPath } from '$lib/utils';
import type { AppProfile, CapabilitiesConfig, FilesystemPathEntry } from '$lib/types/profile';

type CapabilityKey = keyof CapabilitiesConfig;

/** Glob metacharacters: an entry containing them is never proven to cover a target. */
const GLOB_CHARS = /[*?[\]{}]/;

/** Capabilities whose loss degrades the app but doesn't break it (advisory, never locked). */
const DEGRADE_NOTES: Partial<Record<CapabilityKey, string>> = {
  gpu: 'Runs without hardware acceleration.',
  audioPlayback: 'No sound output.',
  audioCapture: 'No microphone input.',
  clipboard: 'No copy/paste with the rest of the system.',
};

/**
 * Capabilities that cause outright breakage when off, derived from appType so every
 * catalogued app is covered without per-app data.
 */
export function requiredCapabilities(
  profile: AppProfile,
): Array<{ key: CapabilityKey; reason: string }> {
  switch (profile.appType) {
    case 'gui':
      return [{ key: 'display', reason: 'A GUI app cannot render a window without a display.' }];
    case 'tui':
    case 'cli':
      return [{ key: 'pty', reason: 'Nothing to run the app in without a terminal.' }];
  }
}

/** Degrade-only capabilities currently off: warn, never lock. */
export function degradedCapabilities(
  profile: AppProfile,
): Array<{ key: CapabilityKey; note: string }> {
  const caps = profile.sandbox.capabilities;
  if (!caps) return [];
  const out: Array<{ key: CapabilityKey; note: string }> = [];
  for (const key of Object.keys(DEGRADE_NOTES) as CapabilityKey[]) {
    const note = DEGRADE_NOTES[key];
    if (note && caps[key] === false) out.push({ key, note });
  }
  return out;
}

function normalize(path: string): string {
  const trimmed = path.trim();
  if (trimmed === '') return '';
  const noSlash = trimmed.replace(/\/+$/, '');
  return noSlash === '' ? '/' : noSlash;
}

/** The app's own program location: a macOS bundle root, or the binary's directory. */
function binaryDir(command: string): string {
  if (command.endsWith('.app')) return command;
  const appIdx = command.lastIndexOf('.app/');
  if (appIdx !== -1) return command.slice(0, appIdx + '.app'.length);
  const slash = command.lastIndexOf('/');
  if (slash > 0) return command.slice(0, slash);
  return '';
}

/** Declared own dirs plus their absolute resolved copies (normalized, deduped). */
function ownDirs(profile: AppProfile): string[] {
  const dirs = [...(profile.ownDataDirs ?? []), ...(profile.ownDataDirsResolved ?? [])];
  return [...new Set(dirs.map(normalize).filter((p) => p !== ''))];
}

/** Paths the app owns: its binary location (read) and its own data/config dirs (read+write). */
export function protectedOwnPaths(profile: AppProfile): string[] {
  const paths: string[] = [];
  const bin = normalize(binaryDir(profile.target.command));
  if (bin) paths.push(bin);
  paths.push(...ownDirs(profile));
  return [...new Set(paths)];
}

function covers(deny: string, own: string): boolean {
  if (deny === '/') return true;
  return own === deny || own.startsWith(deny + '/');
}

/** Home-relative remainder of a tilde entry: `''` for bare `~`, the path after
 * `~/` otherwise, `null` when the entry is not a tilde path. */
function tildeRemainder(raw: string): string | null {
  if (raw === '~') return '';
  if (raw.startsWith('~/')) return raw.slice(2);
  return null;
}

/** Suffix-segment match for a tilde remainder against an absolute target:
 * `~/foo` covers targets ending in `/foo` or containing `/foo/` as a segment.
 * Bare `~` (empty remainder) covers everything — an over-match that only
 * shows the dropdown, the safe direction. */
function suffixCovers(rest: string, target: string): boolean {
  if (rest === '') return true;
  const t = normalize(target);
  return t.endsWith('/' + rest) || t.includes('/' + rest + '/');
}

/**
 * Whether a rule entry provably covers `target`. Concrete paths match exactly
 * or by prefix. Tilde entries (`~/...`) are stored verbatim and expanded by the
 * runtime against the real home directory, which the webview cannot see, so
 * they match by suffix segment instead. Relative entries resolve against
 * `workingDir` when it is absolute; otherwise they are unproven. Globs are
 * never proven, same convention as `ownFileConflict`.
 */
function provenCovers(
  entry: FilesystemPathEntry,
  target: string,
  workingDir?: string | null,
): boolean {
  const raw = normalize(entryPath(entry));
  if (raw === '') return false;
  const rest = tildeRemainder(raw);
  if (rest !== null) return GLOB_CHARS.test(rest) ? false : suffixCovers(rest, target);
  if (GLOB_CHARS.test(raw)) return false;
  if (raw.startsWith('/')) return covers(raw, target);
  if (workingDir && workingDir.startsWith('/')) {
    return covers(normalize(workingDir + '/' + raw), target);
  }
  return false;
}

/** Whether an `allowRead` entry restores read access for a target already
 * proven hidden by `coveringDenials`. Absolute entries prove it by prefix
 * match. Tilde entries prove it only when they sit at or under a covering
 * tilde deny entry (home-relative containment) and suffix-match the target:
 * suffix matching alone cannot prove containment, so `~/foo` under a
 * `~/.ssh` deny would falsely un-hide `/home/u/.ssh/foo` when the real allow
 * entry is `/home/u/foo`. */
function allowRestores(
  entry: FilesystemPathEntry,
  coveringDenials: FilesystemPathEntry[],
  target: string,
  workingDir?: string | null,
): boolean {
  const raw = normalize(entryPath(entry));
  const rest = tildeRemainder(raw);
  if (rest !== null) {
    if (GLOB_CHARS.test(rest)) return false;
    const underCoveringDeny = coveringDenials.some((deny) => {
      const dRest = tildeRemainder(normalize(entryPath(deny)));
      return dRest !== null && (dRest === '' || rest === dRest || rest.startsWith(dRest + '/'));
    });
    return underCoveringDeny && suffixCovers(rest, target);
  }
  return provenCovers(entry, target, workingDir);
}

/**
 * Whether the app can currently read `target`. Everything outside `denyRead` is
 * readable (Linux base is `--ro-bind / /`, macOS Seatbelt allows `file-read*`
 * by default); `denyRead` holes are carved back out by `allowRead`. Used by the
 * Activity tab to pick the grant a write-blocked row needs.
 */
export function hasReadAccess(profile: AppProfile, target: string): boolean {
  const fs = profile.sandbox.filesystem;
  if (fs.disabled) return true;
  const t = normalize(target);
  const workingDir = profile.target.workingDir ?? null;
  const coveringDenials = (fs.denyRead ?? []).filter((entry) => provenCovers(entry, t, workingDir));
  if (coveringDenials.length === 0) return true;
  return (fs.allowRead ?? []).some((entry) => allowRestores(entry, coveringDenials, t, workingDir));
}

/**
 * Whether a deny entry would hide the app's own files. Conservative: globs are not proven
 * (allowed), so this errs toward allowing and never falsely blocks. Binary dir is read-only
 * by design, so denyWrite only checks own data dirs.
 */
export function ownFileConflict(
  profile: AppProfile,
  field: 'denyRead' | 'denyWrite',
  entry: FilesystemPathEntry,
): string | null {
  const deny = normalize(entryPath(entry));
  if (deny === '' || GLOB_CHARS.test(deny)) return null;
  const ownPaths =
    field === 'denyRead' ? protectedOwnPaths(profile) : ownDirs(profile);
  for (const own of ownPaths) {
    if (covers(deny, own)) {
      return field === 'denyRead'
        ? "This path covers the app's own files — it must be able to read them to start."
        : "This path covers the app's own files — it must be able to write them.";
    }
  }
  return null;
}