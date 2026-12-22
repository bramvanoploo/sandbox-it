import { inferenceRules, isLoopbackRule, rebuildInferenceDomains } from './inference';
import type {
  AppProfile,
  CapabilitiesConfig,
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
  | 'cred.files'
  | 'cred.envVars'
  | 'cred.allowPlaintextInject'
  | 'mac.allowBrowserProcess'
  | 'mac.allowAppleEvents'
  | 'mac.allowProcessSignals'
  | 'mac.enableWeakerNetworkIsolation';

const CAP_KEYS = [
  'display',
  'gpu',
  'audioPlayback',
  'audioCapture',
  'videoCapture',
  'desktopPortals',
  'clipboard',
  'pty',
] as const;

function fsKey(entries: FilesystemPathEntry[] | undefined): string[] {
  return (entries ?? [])
    .map((e) => entryPath(e) + (typeof e === 'object' ? '|literal' : ''))
    .sort();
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

function sameList(a: (string | number)[], b: (string | number)[]): boolean {
  return a.length === b.length && a.every((v, i) => v === b[i]);
}

function clone<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

/** Fields of `current` that differ from `baseline`. List order and inference-derived loopback
 * rules are not treated as modifications. */
export function diffSandbox(
  current: SandboxRuntimeConfig,
  baseline: SandboxRuntimeConfig,
  inferenceEntries?: InferenceServerEntry[],
): Set<SandboxFieldKey> {
  const changed = new Set<SandboxFieldKey>();

  for (const key of CAP_KEYS) {
    if ((current.capabilities?.[key] ?? false) !== (baseline.capabilities?.[key] ?? false)) {
      changed.add(`cap.${key}` as SandboxFieldKey);
    }
  }

  const net = current.network;
  const baseNet = baseline.network;
  if ((net.disabled ?? false) !== (baseNet.disabled ?? false)) changed.add('net.disabled');
  if (!sameList(domainsKey(net.allowedDomains, inferenceEntries), domainsKey(baseNet.allowedDomains, inferenceEntries))) {
    changed.add('net.allowed');
  }
  if (!sameList([...net.deniedDomains].sort(), [...baseNet.deniedDomains].sort())) changed.add('net.denied');
  if (!sameList([...(net.allowedPorts ?? [])].sort((a, b) => a - b), [...(baseNet.allowedPorts ?? [])].sort((a, b) => a - b))) {
    changed.add('net.allowedPorts');
  }
  if (!sameList([...(net.deniedPorts ?? [])].sort((a, b) => a - b), [...(baseNet.deniedPorts ?? [])].sort((a, b) => a - b))) {
    changed.add('net.deniedPorts');
  }
  if ((net.allowLocalBinding ?? false) !== (baseNet.allowLocalBinding ?? false)) changed.add('net.allowLocalBinding');
  if ((net.allowAllUnixSockets ?? false) !== (baseNet.allowAllUnixSockets ?? false)) changed.add('net.allowAllUnixSockets');
  if (!sameList([...(net.allowUnixSockets ?? [])].sort(), [...(baseNet.allowUnixSockets ?? [])].sort())) changed.add('net.allowUnixSockets');
  if ((net.allowUnauthenticatedHttpProxy ?? false) !== (baseNet.allowUnauthenticatedHttpProxy ?? false)) {
    changed.add('net.allowUnauthenticatedHttpProxy');
  }
  if (!sameList([...(net.allowMachLookup ?? [])].sort(), [...(baseNet.allowMachLookup ?? [])].sort())) {
    changed.add('net.allowMachLookup');
  }

  const fs = current.filesystem;
  const baseFs = baseline.filesystem;
  if ((fs.disabled ?? false) !== (baseFs.disabled ?? false)) changed.add('fs.disabled');
  if (!sameList(fsKey(fs.denyRead), fsKey(baseFs.denyRead))) changed.add('fs.denyRead');
  if (!sameList(fsKey(fs.allowRead), fsKey(baseFs.allowRead))) changed.add('fs.allowRead');
  if (!sameList(fsKey(fs.allowWrite), fsKey(baseFs.allowWrite))) changed.add('fs.allowWrite');
  if (!sameList(fsKey(fs.denyWrite), fsKey(baseFs.denyWrite))) changed.add('fs.denyWrite');
  if ((fs.allowGitConfig ?? false) !== (baseFs.allowGitConfig ?? false)) changed.add('fs.allowGitConfig');
  if (!sameList([...(fs.allowDevices ?? [])].sort(), [...(baseFs.allowDevices ?? [])].sort())) changed.add('fs.allowDevices');

  const cred = current.credentials;
  const baseCred = baseline.credentials;
  const credJson = (c: typeof baseCred, key: 'files' | 'envVars') =>
    JSON.stringify(
      [...(c?.[key] ?? [])].sort((a, b) =>
        ('path' in a ? a.path : a.name).localeCompare('path' in b ? b.path : b.name),
      ),
    );
  if (credJson(cred, 'files') !== credJson(baseCred, 'files')) changed.add('cred.files');
  if (credJson(cred, 'envVars') !== credJson(baseCred, 'envVars')) changed.add('cred.envVars');
  if ((cred?.allowPlaintextInject ?? false) !== (baseCred?.allowPlaintextInject ?? false)) {
    changed.add('cred.allowPlaintextInject');
  }

  if ((current.allowBrowserProcess ?? false) !== (baseline.allowBrowserProcess ?? false)) {
    changed.add('mac.allowBrowserProcess');
  }
  if ((current.allowAppleEvents ?? false) !== (baseline.allowAppleEvents ?? false)) {
    changed.add('mac.allowAppleEvents');
  }
  if ((current.allowProcessSignals ?? false) !== (baseline.allowProcessSignals ?? false)) {
    changed.add('mac.allowProcessSignals');
  }
  if ((current.enableWeakerNetworkIsolation ?? false) !== (baseline.enableWeakerNetworkIsolation ?? false)) {
    changed.add('mac.enableWeakerNetworkIsolation');
  }

  return changed;
}

/** Restores the baseline value of one field, in place. */
export function resetField(
  profile: AppProfile,
  key: SandboxFieldKey,
  baseline: SandboxRuntimeConfig,
): void {
  const sandbox = profile.sandbox;
  if (key.startsWith('cap.')) {
    const caps: CapabilitiesConfig = sandbox.capabilities ?? {
      display: false,
      gpu: false,
      audioPlayback: false,
      audioCapture: false,
      videoCapture: false,
      desktopPortals: false,
      clipboard: false,
      pty: false,
    };
    sandbox.capabilities = caps;
    const field = key.slice(4) as keyof CapabilitiesConfig;
    caps[field] = baseline.capabilities?.[field] ?? false;
    return;
  }
  if (key.startsWith('net.')) {
    const net = sandbox.network;
    const base = baseline.network;
    switch (key) {
      case 'net.disabled':
        net.disabled = base.disabled;
        break;
      case 'net.allowed': {
        // Inference picks rewrite loopback rules; keep them in sync with the reset.
        const entries = profile.inferenceServers ?? [];
        net.allowedDomains =
          entries.length > 0
            ? rebuildInferenceDomains([...base.allowedDomains], [], entries)
            : [...base.allowedDomains];
        break;
      }
      case 'net.denied':
        net.deniedDomains = [...base.deniedDomains];
        break;
      case 'net.allowedPorts':
        net.allowedPorts = base.allowedPorts ? [...base.allowedPorts] : undefined;
        break;
      case 'net.deniedPorts':
        net.deniedPorts = base.deniedPorts ? [...base.deniedPorts] : undefined;
        break;
      case 'net.allowLocalBinding':
        net.allowLocalBinding = base.allowLocalBinding;
        break;
      case 'net.allowAllUnixSockets':
        net.allowAllUnixSockets = base.allowAllUnixSockets;
        break;
      case 'net.allowUnixSockets':
        net.allowUnixSockets = base.allowUnixSockets ? [...base.allowUnixSockets] : undefined;
        break;
      case 'net.allowUnauthenticatedHttpProxy':
        net.allowUnauthenticatedHttpProxy = base.allowUnauthenticatedHttpProxy;
        break;
      case 'net.allowMachLookup':
        net.allowMachLookup = base.allowMachLookup ? [...base.allowMachLookup] : undefined;
        break;
    }
    return;
  }
  if (key.startsWith('fs.')) {
    const fs = sandbox.filesystem;
    const base = baseline.filesystem;
    switch (key) {
      case 'fs.disabled':
        fs.disabled = base.disabled;
        break;
      case 'fs.denyRead':
        fs.denyRead = clone(base.denyRead);
        break;
      case 'fs.allowRead':
        fs.allowRead = base.allowRead ? clone(base.allowRead) : undefined;
        break;
      case 'fs.allowWrite':
        fs.allowWrite = clone(base.allowWrite);
        break;
      case 'fs.denyWrite':
        fs.denyWrite = clone(base.denyWrite);
        break;
      case 'fs.allowGitConfig':
        fs.allowGitConfig = base.allowGitConfig;
        break;
      case 'fs.allowDevices':
        fs.allowDevices = base.allowDevices ? [...base.allowDevices] : undefined;
        break;
    }
    return;
  }
  const cred = sandbox.credentials;
  const base = baseline.credentials;
  switch (key) {
    case 'cred.files': {
      const target = cred ?? (sandbox.credentials = {});
      target.files = base?.files ? clone(base.files) : undefined;
      break;
    }
    case 'cred.envVars': {
      const target = cred ?? (sandbox.credentials = {});
      target.envVars = base?.envVars ? clone(base.envVars) : undefined;
      break;
    }
    case 'cred.allowPlaintextInject': {
      const target = cred ?? (sandbox.credentials = {});
      target.allowPlaintextInject = base?.allowPlaintextInject;
      break;
    }
    case 'mac.allowBrowserProcess':
      sandbox.allowBrowserProcess = baseline.allowBrowserProcess;
      break;
    case 'mac.allowAppleEvents':
      sandbox.allowAppleEvents = baseline.allowAppleEvents;
      break;
    case 'mac.allowProcessSignals':
      sandbox.allowProcessSignals = baseline.allowProcessSignals;
      break;
    case 'mac.enableWeakerNetworkIsolation':
      sandbox.enableWeakerNetworkIsolation = baseline.enableWeakerNetworkIsolation;
      break;
  }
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

export type ChangeArea = 'files' | 'network' | 'hardware' | 'credentials';

export interface ChangeDescription {
  area: ChangeArea;
  label: string;
  detail: string;
}

type FieldMeta = {
  key: SandboxFieldKey;
  area: ChangeArea;
  label: string;
  /** `on-off` reads the flag as-is, `protection` inverts it (disabled = no protection). */
  kind: 'on-off' | 'protection' | 'list';
};

/** Ordered by area so `describeChanges` output is already grouped for the UI. */
const FIELD_META: FieldMeta[] = [
  { key: 'fs.allowWrite', area: 'files', label: 'Can edit', kind: 'list' },
  { key: 'fs.denyWrite', area: 'files', label: "Can't edit", kind: 'list' },
  { key: 'fs.denyRead', area: 'files', label: 'Hidden', kind: 'list' },
  { key: 'fs.allowRead', area: 'files', label: 'Visible even if hidden', kind: 'list' },
  { key: 'fs.disabled', area: 'files', label: 'Filesystem protection', kind: 'protection' },
  { key: 'fs.allowGitConfig', area: 'files', label: 'Allow .git/config writes', kind: 'on-off' },
  { key: 'fs.allowDevices', area: 'files', label: 'Device paths', kind: 'list' },
  { key: 'net.disabled', area: 'network', label: 'Open internet', kind: 'on-off' },
  { key: 'net.allowed', area: 'network', label: 'Allowed websites', kind: 'list' },
  { key: 'net.denied', area: 'network', label: 'Blocked websites', kind: 'list' },
  { key: 'net.allowedPorts', area: 'network', label: 'Allowed ports', kind: 'list' },
  { key: 'net.deniedPorts', area: 'network', label: 'Blocked ports', kind: 'list' },
  { key: 'net.allowLocalBinding', area: 'network', label: 'Allow apps to listen on local ports', kind: 'on-off' },
  { key: 'net.allowAllUnixSockets', area: 'network', label: 'All unix sockets', kind: 'on-off' },
  { key: 'net.allowUnixSockets', area: 'network', label: 'Specific unix sockets', kind: 'list' },
  { key: 'net.allowUnauthenticatedHttpProxy', area: 'network', label: 'Allow unauthenticated proxy', kind: 'on-off' },
  { key: 'net.allowMachLookup', area: 'network', label: 'Mach / XPC services', kind: 'list' },
  { key: 'cap.display', area: 'hardware', label: 'Display & Windows', kind: 'on-off' },
  { key: 'cap.gpu', area: 'hardware', label: 'GPU Acceleration', kind: 'on-off' },
  { key: 'cap.audioPlayback', area: 'hardware', label: 'Audio Output (Speakers)', kind: 'on-off' },
  { key: 'cap.audioCapture', area: 'hardware', label: 'Microphone (Audio Input)', kind: 'on-off' },
  { key: 'cap.videoCapture', area: 'hardware', label: 'Camera (Video Input)', kind: 'on-off' },
  { key: 'cap.desktopPortals', area: 'hardware', label: 'Desktop Portals & File Pickers', kind: 'on-off' },
  { key: 'cap.clipboard', area: 'hardware', label: 'Clipboard', kind: 'on-off' },
  { key: 'cap.pty', area: 'hardware', label: 'Terminal (PTY)', kind: 'on-off' },
  { key: 'mac.allowBrowserProcess', area: 'hardware', label: 'Browser / Electron process support', kind: 'on-off' },
  { key: 'mac.allowAppleEvents', area: 'hardware', label: 'Apple Events & open links', kind: 'on-off' },
  { key: 'mac.enableWeakerNetworkIsolation', area: 'hardware', label: 'System TLS / configd lookup', kind: 'on-off' },
  { key: 'mac.allowProcessSignals', area: 'hardware', label: 'Cross-sandbox process signals', kind: 'on-off' },
  { key: 'cred.files', area: 'credentials', label: 'Credential files', kind: 'list' },
  { key: 'cred.envVars', area: 'credentials', label: 'Environment variables', kind: 'list' },
  { key: 'cred.allowPlaintextInject', area: 'credentials', label: 'Plaintext injection', kind: 'on-off' },
];

function fsPaths(entries: FilesystemPathEntry[] | undefined): string[] {
  return (entries ?? []).map(entryPath).sort();
}

/** Comparable display value of one field: a flag, or the list's entries as strings. */
function fieldValue(
  key: SandboxFieldKey,
  cfg: SandboxRuntimeConfig,
  inferenceEntries?: InferenceServerEntry[],
): boolean | string[] {
  switch (key) {
    case 'cap.display':
      return cfg.capabilities?.display ?? false;
    case 'cap.gpu':
      return cfg.capabilities?.gpu ?? false;
    case 'cap.audioPlayback':
      return cfg.capabilities?.audioPlayback ?? false;
    case 'cap.audioCapture':
      return cfg.capabilities?.audioCapture ?? false;
    case 'cap.videoCapture':
      return cfg.capabilities?.videoCapture ?? false;
    case 'cap.desktopPortals':
      return cfg.capabilities?.desktopPortals ?? false;
    case 'cap.clipboard':
      return cfg.capabilities?.clipboard ?? false;
    case 'cap.pty':
      return cfg.capabilities?.pty ?? false;
    case 'net.disabled':
      return cfg.network.disabled ?? false;
    case 'net.allowed':
      return domainsKey(cfg.network.allowedDomains, inferenceEntries);
    case 'net.denied':
      return [...cfg.network.deniedDomains].sort();
    case 'net.allowedPorts':
      return [...(cfg.network.allowedPorts ?? [])].sort((a, b) => a - b).map(String);
    case 'net.deniedPorts':
      return [...(cfg.network.deniedPorts ?? [])].sort((a, b) => a - b).map(String);
    case 'net.allowLocalBinding':
      return cfg.network.allowLocalBinding ?? false;
    case 'net.allowAllUnixSockets':
      return cfg.network.allowAllUnixSockets ?? false;
    case 'net.allowUnixSockets':
      return [...(cfg.network.allowUnixSockets ?? [])].sort();
    case 'net.allowUnauthenticatedHttpProxy':
      return cfg.network.allowUnauthenticatedHttpProxy ?? false;
    case 'net.allowMachLookup':
      return [...(cfg.network.allowMachLookup ?? [])].sort();
    case 'fs.disabled':
      return !(cfg.filesystem.disabled ?? false);
    case 'fs.denyRead':
      return fsPaths(cfg.filesystem.denyRead);
    case 'fs.allowRead':
      return fsPaths(cfg.filesystem.allowRead);
    case 'fs.allowWrite':
      return fsPaths(cfg.filesystem.allowWrite);
    case 'fs.denyWrite':
      return fsPaths(cfg.filesystem.denyWrite);
    case 'fs.allowGitConfig':
      return cfg.filesystem.allowGitConfig ?? false;
    case 'fs.allowDevices':
      return [...(cfg.filesystem.allowDevices ?? [])].sort();
    case 'cred.files':
      return (cfg.credentials?.files ?? []).map((f) => `${f.path}: ${f.mode}`).sort();
    case 'cred.envVars':
      return (cfg.credentials?.envVars ?? []).map((v) => `${v.name}: ${v.mode}`).sort();
    case 'cred.allowPlaintextInject':
      return cfg.credentials?.allowPlaintextInject ?? false;
    case 'mac.allowBrowserProcess':
      return cfg.allowBrowserProcess ?? false;
    case 'mac.allowAppleEvents':
      return cfg.allowAppleEvents ?? false;
    case 'mac.allowProcessSignals':
      return cfg.allowProcessSignals ?? false;
    case 'mac.enableWeakerNetworkIsolation':
      return cfg.enableWeakerNetworkIsolation ?? false;
  }
}

const MAX_DETAIL_ENTRIES = 3;
const MAX_VALUE_LENGTH = 40;

function truncate(value: string): string {
  return value.length > MAX_VALUE_LENGTH ? `${value.slice(0, MAX_VALUE_LENGTH - 1)}…` : value;
}

function listDetail(before: string[], after: string[]): string {
  const parts = [
    ...after.filter((v) => !before.includes(v)).map((v) => `+ ${truncate(v)}`),
    ...before.filter((v) => !after.includes(v)).map((v) => `− ${truncate(v)}`),
  ];
  const shown = parts.slice(0, MAX_DETAIL_ENTRIES);
  if (parts.length > shown.length) shown.push(`+${parts.length - shown.length} more`);
  return shown.join(', ');
}

/** Human-readable description of every field that differs, grouped by area. */
export function describeChanges(
  current: SandboxRuntimeConfig,
  baseline: SandboxRuntimeConfig,
  inferenceEntries?: InferenceServerEntry[],
): ChangeDescription[] {
  const changed = diffSandbox(current, baseline, inferenceEntries);
  const out: ChangeDescription[] = [];
  for (const meta of FIELD_META) {
    if (!changed.has(meta.key)) continue;
    const before = fieldValue(meta.key, baseline, inferenceEntries);
    const after = fieldValue(meta.key, current, inferenceEntries);
    const detail =
      meta.kind === 'list'
        ? listDetail(before as string[], after as string[])
        : `${before ? 'on' : 'off'} → ${after ? 'on' : 'off'}`;
    out.push({ area: meta.area, label: meta.label, detail });
  }
  return out;
}

/** First preset whose config the profile matches exactly, else null. */
export function matchingPresetId(
  presets: PresetDefinition[],
  configs: Record<string, SandboxRuntimeConfig>,
  current: SandboxRuntimeConfig,
  inferenceEntries?: InferenceServerEntry[],
): string | null {
  for (const preset of presets) {
    const config = configs[preset.id];
    if (config && diffSandbox(current, config, inferenceEntries).size === 0) return preset.id;
  }
  return null;
}

/** First custom preset whose config the profile matches exactly, else null.
 * Pass the scope-filtered list (global or the profile's own category). */
export function matchingCustomPreset(
  presets: CustomPreset[],
  current: SandboxRuntimeConfig,
  inferenceEntries?: InferenceServerEntry[],
): CustomPreset | null {
  for (const preset of presets) {
    if (diffSandbox(current, preset.config, inferenceEntries).size === 0) return preset;
  }
  return null;
}