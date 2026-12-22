import { entryPath } from '$lib/utils';
import type { AppProfile, CapabilitiesConfig, FilesystemPathEntry } from '$lib/types/profile';

type CapabilityKey = keyof CapabilitiesConfig;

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
  if (deny === '' || /[*?[\]{}]/.test(deny)) return null;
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