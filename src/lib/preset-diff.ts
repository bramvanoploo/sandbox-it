import { inferenceRules, isLoopbackRule, rebuildInferenceDomains } from './inference';
import type {
  AppProfile,
  CapabilitiesConfig,
  CredentialsConfig,
  CustomPreset,
  FilesystemPathEntry,
  InferenceServerEntry,
  PresetDefinition,
  SandboxRuntimeConfig,
} from '$lib/types/profile';
import { entryPath } from './utils';

export type SandboxFieldKey =
  | 'cap.display'
  | 'cap.gpu'
  | 'cap.audioPlayback'
  | 'cap.audioCapture'
  | 'cap.videoCapture'
  | 'cap.desktopPortals'
  | 'cap.clipboard'
  | 'cap.pty'
  | 'net.disabled'
  | 'net.allowed'
  | 'net.denied'
  | 'net.allowedPorts'
  | 'net.deniedPorts'
  | 'net.allowLocalBinding'
  | 'net.allowAllUnixSockets'
  | 'net.allowUnixSockets'
  | 'net.allowUnauthenticatedHttpProxy'
  | 'net.allowMachLookup'
  | 'fs.disabled'
  | 'fs.denyRead'
  | 'fs.allowRead'
  | 'fs.allowWrite'
  | 'fs.denyWrite'
  | 'fs.allowGitConfig'
  | 'fs.allowDevices'
  | 'telemetry.filesystem'
  | 'cred.files'
  | 'cred.envVars'
  | 'cred.allowPlaintextInject'
  | 'mac.allowBrowserProcess'
  | 'mac.allowAppleEvents'
  | 'mac.allowProcessSignals'
  | 'mac.enableWeakerNetworkIsolation';

/** The inputs every comparison needs: the profile's config, the config it is
 * measured against, the inference servers whose loopback picks are not changes,
 * and the app's identity dirs (ownDataDirs) which stay out of shared presets. */
export interface SandboxCompare {
  sandbox: SandboxRuntimeConfig;
  baseline: SandboxRuntimeConfig;
  inference?: InferenceServerEntry[];
  ownDataDirs?: string[];
}

/** Raw and home-expanded forms of a profile's ownDataDirs for diff filtering. */
export function ownDirsOf(
  profile: Pick<AppProfile, 'ownDataDirs' | 'ownDataDirsResolved'>,
): string[] {
  return [...(profile.ownDataDirs ?? []), ...(profile.ownDataDirsResolved ?? [])];
}

function domainsKey(domains: string[], inferenceEntries?: InferenceServerEntry[]): string[] {
  let out = domains;
  if (inferenceEntries && inferenceEntries.length > 0) {
    // Inference picks rewrite loopback rules; they are not user modifications.
    const derived = new Set(inferenceEntries.flatMap(inferenceRules));
    out = out.filter((d) => !isLoopbackRule(d) && !derived.has(d));
  }
  return [...out].sort();
}

function literalIfGlob(path: string): FilesystemPathEntry {
  return /[?[\]{}]/.test(path) ? { path, literal: true } : path;
}

/** Display form of fs entries; keeps the literal marker so a plain→literal tweak is visible. */
function fsDisplay(entries: FilesystemPathEntry[] | undefined, ignorePaths?: string[]): string[] {
  let list = entries ?? [];
  if (ignorePaths && ignorePaths.length > 0) {
    const ignored = new Set(ignorePaths);
    list = list.filter((e) => !ignored.has(entryPath(e)));
  }
  return list
    .map((e) => entryPath(e) + (typeof e === 'object' ? ' (literal)' : ''))
    .sort();
}

function portsKey(ports: number[] | undefined): string[] {
  return [...(ports ?? [])].sort((a, b) => a - b).map(String);
}

function sameList(a: string[], b: string[]): boolean {
  return a.length === b.length && a.every((v, i) => v === b[i]);
}

function clone<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

function capsOf(profile: AppProfile): CapabilitiesConfig {
  return (profile.sandbox.capabilities ??= {
    display: false,
    gpu: false,
    audioPlayback: false,
    audioCapture: false,
    videoCapture: false,
    desktopPortals: false,
    clipboard: false,
    pty: false,
  });
}

function credOf(profile: AppProfile): CredentialsConfig {
  return (profile.sandbox.credentials ??= {});
}

export type ChangeArea = 'files' | 'network' | 'hardware' | 'credentials';

export interface ChangeDescription {
  area: ChangeArea;
  label: string;
  /** One entry per line: list deltas (+/− path) or the single on→off flag line. */
  detail: string[];
}

type CompareCtx = Pick<SandboxCompare, 'inference' | 'ownDataDirs'>;

type FieldMeta = {
  key: SandboxFieldKey;
  area: ChangeArea;
  label: string;
  /** Comparable display value: a flag, or the list's entries as sorted strings. */
  read: (cfg: SandboxRuntimeConfig, ctx: CompareCtx) => boolean | string[];
  /** Restores the baseline value of this field in the profile, in place. */
  reset: (profile: AppProfile, baseline: SandboxRuntimeConfig) => void;
};

/** One entry per sandbox field — the single source for diffing, describing and
 * restoring. Adding a field means adding one row here plus its tab control. */
const FIELD_META: FieldMeta[] = [
  {
    key: 'fs.allowWrite',
    area: 'files',
    label: 'Can edit',
    read: (c, ctx) => fsDisplay(c.filesystem.allowWrite, ctx.ownDataDirs),
    reset: (p, b) => {
      const next = clone(b.filesystem.allowWrite);
      for (const dir of p.ownDataDirs ?? []) {
        const trimmed = dir.trim();
        if (trimmed && !next.some((e) => entryPath(e) === trimmed)) {
          next.push(literalIfGlob(trimmed));
        }
      }
      p.sandbox.filesystem.allowWrite = next;
    },
  },
  {
    key: 'fs.denyWrite',
    area: 'files',
    label: "Can't edit",
    read: (c, ctx) => fsDisplay(c.filesystem.denyWrite, ctx.ownDataDirs),
    reset: (p, b) => {
      const own = new Set(ownDirsOf(p));
      p.sandbox.filesystem.denyWrite = clone(b.filesystem.denyWrite).filter(
        (e) => !own.has(entryPath(e)),
      );
    },
  },
  {
    key: 'fs.denyRead',
    area: 'files',
    label: 'Hidden',
    read: (c, ctx) => fsDisplay(c.filesystem.denyRead, ctx.ownDataDirs),
    reset: (p, b) => {
      const own = new Set(ownDirsOf(p));
      p.sandbox.filesystem.denyRead = clone(b.filesystem.denyRead).filter(
        (e) => !own.has(entryPath(e)),
      );
    },
  },
  {
    key: 'fs.allowRead',
    area: 'files',
    label: 'Visible even if hidden',
    read: (c) => fsDisplay(c.filesystem.allowRead),
    reset: (p, b) => {
      p.sandbox.filesystem.allowRead = b.filesystem.allowRead ? clone(b.filesystem.allowRead) : undefined;
    },
  },
  {
    key: 'fs.disabled',
    area: 'files',
    label: 'Filesystem protection',
    read: (c) => !(c.filesystem.disabled ?? false),
    reset: (p, b) => {
      p.sandbox.filesystem.disabled = b.filesystem.disabled;
    },
  },
  {
    key: 'fs.allowGitConfig',
    area: 'files',
    label: 'Allow .git/config writes',
    read: (c) => c.filesystem.allowGitConfig ?? false,
    reset: (p, b) => {
      p.sandbox.filesystem.allowGitConfig = b.filesystem.allowGitConfig;
    },
  },
  {
    key: 'fs.allowDevices',
    area: 'files',
    label: 'Device paths',
    read: (c) => [...(c.filesystem.allowDevices ?? [])].sort(),
    reset: (p, b) => {
      p.sandbox.filesystem.allowDevices = b.filesystem.allowDevices
        ? [...b.filesystem.allowDevices]
        : undefined;
    },
  },
  {
    key: 'telemetry.filesystem',
    area: 'hardware',
    label: 'File-block telemetry',
    read: (c) => c.telemetry?.filesystem ?? true,
    reset: (p, b) => {
      p.sandbox.telemetry = b.telemetry ? { ...b.telemetry } : undefined;
    },
  },
  {
    key: 'net.disabled',
    area: 'network',
    label: 'Open internet',
    read: (c) => c.network.disabled ?? false,
    reset: (p, b) => {
      p.sandbox.network.disabled = b.network.disabled;
    },
  },
  {
    key: 'net.allowed',
    area: 'network',
    label: 'Allowed websites',
    read: (c, ctx) => domainsKey(c.network.allowedDomains, ctx.inference),
    reset: (p, b) => {
      // Inference picks rewrite loopback rules; keep them in sync with the reset.
      const entries = p.inferenceServers ?? [];
      p.sandbox.network.allowedDomains =
        entries.length > 0
          ? rebuildInferenceDomains([...b.network.allowedDomains], [], entries)
          : [...b.network.allowedDomains];
    },
  },
  {
    key: 'net.denied',
    area: 'network',
    label: 'Blocked websites',
    read: (c) => [...c.network.deniedDomains].sort(),
    reset: (p, b) => {
      p.sandbox.network.deniedDomains = [...b.network.deniedDomains];
    },
  },
  {
    key: 'net.allowedPorts',
    area: 'network',
    label: 'Allowed ports',
    read: (c) => portsKey(c.network.allowedPorts),
    reset: (p, b) => {
      p.sandbox.network.allowedPorts = b.network.allowedPorts ? [...b.network.allowedPorts] : undefined;
    },
  },
  {
    key: 'net.deniedPorts',
    area: 'network',
    label: 'Blocked ports',
    read: (c) => portsKey(c.network.deniedPorts),
    reset: (p, b) => {
      p.sandbox.network.deniedPorts = b.network.deniedPorts ? [...b.network.deniedPorts] : undefined;
    },
  },
  {
    key: 'net.allowLocalBinding',
    area: 'network',
    label: 'Allow apps to listen on local ports',
    read: (c) => c.network.allowLocalBinding ?? false,
    reset: (p, b) => {
      p.sandbox.network.allowLocalBinding = b.network.allowLocalBinding;
    },
  },
  {
    key: 'net.allowAllUnixSockets',
    area: 'network',
    label: 'All unix sockets',
    read: (c) => c.network.allowAllUnixSockets ?? false,
    reset: (p, b) => {
      p.sandbox.network.allowAllUnixSockets = b.network.allowAllUnixSockets;
    },
  },
  {
    key: 'net.allowUnixSockets',
    area: 'network',
    label: 'Specific unix sockets',
    read: (c) => [...(c.network.allowUnixSockets ?? [])].sort(),
    reset: (p, b) => {
      p.sandbox.network.allowUnixSockets = b.network.allowUnixSockets
        ? [...b.network.allowUnixSockets]
        : undefined;
    },
  },
  {
    key: 'net.allowUnauthenticatedHttpProxy',
    area: 'network',
    label: 'Allow unauthenticated proxy',
    read: (c) => c.network.allowUnauthenticatedHttpProxy ?? false,
    reset: (p, b) => {
      p.sandbox.network.allowUnauthenticatedHttpProxy = b.network.allowUnauthenticatedHttpProxy;
    },
  },
  {
    key: 'net.allowMachLookup',
    area: 'network',
    label: 'Mach / XPC services',
    read: (c) => [...(c.network.allowMachLookup ?? [])].sort(),
    reset: (p, b) => {
      p.sandbox.network.allowMachLookup = b.network.allowMachLookup ? [...b.network.allowMachLookup] : undefined;
    },
  },
  {
    key: 'cap.display',
    area: 'hardware',
    label: 'Display & Windows',
    read: (c) => c.capabilities?.display ?? false,
    reset: (p, b) => {
      capsOf(p).display = b.capabilities?.display ?? false;
    },
  },
  {
    key: 'cap.gpu',
    area: 'hardware',
    label: 'GPU Acceleration',
    read: (c) => c.capabilities?.gpu ?? false,
    reset: (p, b) => {
      capsOf(p).gpu = b.capabilities?.gpu ?? false;
    },
  },
  {
    key: 'cap.audioPlayback',
    area: 'hardware',
    label: 'Audio Output (Speakers)',
    read: (c) => c.capabilities?.audioPlayback ?? false,
    reset: (p, b) => {
      capsOf(p).audioPlayback = b.capabilities?.audioPlayback ?? false;
    },
  },
  {
    key: 'cap.audioCapture',
    area: 'hardware',
    label: 'Microphone (Audio Input)',
    read: (c) => c.capabilities?.audioCapture ?? false,
    reset: (p, b) => {
      capsOf(p).audioCapture = b.capabilities?.audioCapture ?? false;
    },
  },
  {
    key: 'cap.videoCapture',
    area: 'hardware',
    label: 'Camera (Video Input)',
    read: (c) => c.capabilities?.videoCapture ?? false,
    reset: (p, b) => {
      capsOf(p).videoCapture = b.capabilities?.videoCapture ?? false;
    },
  },
  {
    key: 'cap.desktopPortals',
    area: 'hardware',
    label: 'Desktop Portals & File Pickers',
    read: (c) => c.capabilities?.desktopPortals ?? false,
    reset: (p, b) => {
      capsOf(p).desktopPortals = b.capabilities?.desktopPortals ?? false;
    },
  },
  {
    key: 'cap.clipboard',
    area: 'hardware',
    label: 'Clipboard',
    read: (c) => c.capabilities?.clipboard ?? false,
    reset: (p, b) => {
      capsOf(p).clipboard = b.capabilities?.clipboard ?? false;
    },
  },
  {
    key: 'cap.pty',
    area: 'hardware',
    label: 'Terminal (PTY)',
    read: (c) => c.capabilities?.pty ?? false,
    reset: (p, b) => {
      capsOf(p).pty = b.capabilities?.pty ?? false;
    },
  },
  {
    key: 'mac.allowBrowserProcess',
    area: 'hardware',
    label: 'Browser / Electron process support',
    read: (c) => c.allowBrowserProcess ?? false,
    reset: (p, b) => {
      p.sandbox.allowBrowserProcess = b.allowBrowserProcess;
    },
  },
  {
    key: 'mac.allowAppleEvents',
    area: 'hardware',
    label: 'Apple Events & open links',
    read: (c) => c.allowAppleEvents ?? false,
    reset: (p, b) => {
      p.sandbox.allowAppleEvents = b.allowAppleEvents;
    },
  },
  {
    key: 'mac.enableWeakerNetworkIsolation',
    area: 'hardware',
    label: 'System TLS / configd lookup',
    read: (c) => c.enableWeakerNetworkIsolation ?? false,
    reset: (p, b) => {
      p.sandbox.enableWeakerNetworkIsolation = b.enableWeakerNetworkIsolation;
    },
  },
  {
    key: 'mac.allowProcessSignals',
    area: 'hardware',
    label: 'Cross-sandbox process signals',
    read: (c) => c.allowProcessSignals ?? false,
    reset: (p, b) => {
      p.sandbox.allowProcessSignals = b.allowProcessSignals;
    },
  },
  {
    key: 'cred.files',
    area: 'credentials',
    label: 'Credential files',
    read: (c) => (c.credentials?.files ?? []).map((f) => `${f.path}: ${f.mode}`).sort(),
    reset: (p, b) => {
      credOf(p).files = b.credentials?.files ? clone(b.credentials.files) : undefined;
    },
  },
  {
    key: 'cred.envVars',
    area: 'credentials',
    label: 'Environment variables',
    read: (c) => (c.credentials?.envVars ?? []).map((v) => `${v.name}: ${v.mode}`).sort(),
    reset: (p, b) => {
      credOf(p).envVars = b.credentials?.envVars ? clone(b.credentials.envVars) : undefined;
    },
  },
  {
    key: 'cred.allowPlaintextInject',
    area: 'credentials',
    label: 'Plaintext injection',
    read: (c) => c.credentials?.allowPlaintextInject ?? false,
    reset: (p, b) => {
      credOf(p).allowPlaintextInject = b.credentials?.allowPlaintextInject;
    },
  },
];

/** Fields of `current` that differ from `baseline`. List order, inference-derived
 * loopback rules, and profile ownDataDirs are not treated as modifications. */
export function diffSandbox(ctx: SandboxCompare): Set<SandboxFieldKey> {
  const changed = new Set<SandboxFieldKey>();
  for (const field of FIELD_META) {
    const before = field.read(ctx.baseline, ctx);
    const after = field.read(ctx.sandbox, ctx);
    const differs = Array.isArray(before) ? !sameList(before, after as string[]) : before !== after;
    if (differs) changed.add(field.key);
  }
  return changed;
}

/** Restores the baseline value of one field, in place. */
export function resetField(
  profile: AppProfile,
  key: SandboxFieldKey,
  baseline: SandboxRuntimeConfig,
): void {
  FIELD_META.find((field) => field.key === key)?.reset(profile, baseline);
}

/** Config the profile is based on: its custom preset when present, else the built-in baseline
 * (a dangling customPresetId falls back to the built-in). */
export function baselineFor(
  profile: AppProfile,
  presets: CustomPreset[],
  builtinBaseline: SandboxRuntimeConfig,
): SandboxRuntimeConfig {
  if (!profile.customPresetId) return builtinBaseline;
  const preset = presets.find((p) => p.id === profile.customPresetId);
  return preset ? preset.config : builtinBaseline;
}

const MAX_DETAIL_ENTRIES = 3;
const MAX_VALUE_LENGTH = 40;

function truncate(value: string): string {
  return value.length > MAX_VALUE_LENGTH ? `${value.slice(0, MAX_VALUE_LENGTH - 1)}…` : value;
}

function listDetail(before: string[], after: string[]): string[] {
  const parts = [
    ...after.filter((v) => !before.includes(v)).map((v) => `+ ${truncate(v)}`),
    ...before.filter((v) => !after.includes(v)).map((v) => `− ${truncate(v)}`),
  ];
  const shown = parts.slice(0, MAX_DETAIL_ENTRIES);
  if (parts.length > shown.length) shown.push(`+${parts.length - shown.length} more`);
  return shown;
}

/** Human-readable description of every field that differs, grouped by area. */
export function describeChanges(ctx: SandboxCompare): ChangeDescription[] {
  const changed = diffSandbox(ctx);
  const out: ChangeDescription[] = [];
  for (const meta of FIELD_META) {
    if (!changed.has(meta.key)) continue;
    const before = meta.read(ctx.baseline, ctx);
    const after = meta.read(ctx.sandbox, ctx);
    const detail = Array.isArray(before)
      ? listDetail(before, after as string[])
      : [`${before ? 'on' : 'off'} → ${after ? 'on' : 'off'}`];
    out.push({ area: meta.area, label: meta.label, detail });
  }
  return out;
}

/** First preset whose config the profile matches exactly, else null. */
export function matchingPresetId(
  presets: PresetDefinition[],
  configs: Record<string, SandboxRuntimeConfig>,
  ctx: SandboxCompare,
): string | null {
  for (const preset of presets) {
    const config = configs[preset.id];
    if (
      config &&
      diffSandbox({
        sandbox: ctx.sandbox,
        baseline: config,
        inference: ctx.inference,
        ownDataDirs: ctx.ownDataDirs,
      }).size === 0
    ) {
      return preset.id;
    }
  }
  return null;
}

/** First custom preset whose config the profile matches exactly, else null.
 * Pass the scope-filtered list (global or the profile's own category). */
export function matchingCustomPreset(
  presets: CustomPreset[],
  ctx: SandboxCompare,
): CustomPreset | null {
  for (const preset of presets) {
    if (
      diffSandbox({
        sandbox: ctx.sandbox,
        baseline: preset.config,
        inference: ctx.inference,
        ownDataDirs: ctx.ownDataDirs,
      }).size === 0
    ) {
      return preset;
    }
  }
  return null;
}