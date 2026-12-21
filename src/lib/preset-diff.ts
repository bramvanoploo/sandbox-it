import { inferenceRules, isLoopbackRule, rebuildInferenceDomains } from './inference';
import type {
  AppProfile,
  CapabilitiesConfig,
  CustomPreset,
  FilesystemPathEntry,
  InferenceServerEntry,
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