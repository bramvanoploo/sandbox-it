import { describe, expect, it } from 'vitest';

import { baselineFor, diffSandbox, resetField } from './preset-diff';
import { inferenceRules } from './inference';
import type { AppProfile, CustomPreset, SandboxRuntimeConfig } from '$lib/types/profile';

function baseSandbox(): SandboxRuntimeConfig {
  return {
    capabilities: {
      display: true,
      gpu: false,
      audioPlayback: true,
      audioCapture: false,
      videoCapture: false,
      desktopPortals: false,
      clipboard: false,
      pty: false,
    },
    network: {
      allowedDomains: ['example.com:443'],
      deniedDomains: [],
    },
    filesystem: { denyRead: [], allowWrite: ['~/Music'], denyWrite: [] },
  };
}

function sampleProfile(sandbox: SandboxRuntimeConfig): AppProfile {
  return {
    schemaVersion: 1,
    id: 'app',
    name: 'App',
    appType: 'gui',
    category: 'cli-tool',
    presetId: 'strict',
    customized: true,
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
    sandbox,
  };
}

describe('diffSandbox', () => {
  it('flags only changed fields', () => {
    const baseline = baseSandbox();
    const current = JSON.parse(JSON.stringify(baseline)) as SandboxRuntimeConfig;
    current.capabilities!.gpu = true;
    current.network.allowedDomains.push('other.com:443');

    const changed = diffSandbox(current, baseline);
    expect(changed).toEqual(new Set(['cap.gpu', 'net.allowed']));
  });

  it('inference picks are not modified', () => {
    const ollama = { serverId: 'ollama', host: '127.0.0.1', port: 11434 };
    const baseline = baseSandbox();
    baseline.network.allowedDomains = ['localhost:8080', '127.0.0.1:8080', '[::1]:8080'];
    const current = JSON.parse(JSON.stringify(baseline)) as SandboxRuntimeConfig;
    current.network.allowedDomains = inferenceRules(ollama);

    expect(diffSandbox(current, baseline, [ollama]).size).toBe(0);
  });

  it('baselineFor falls back when the preset is missing', () => {
    const builtin = baseSandbox();
    const profile = sampleProfile(builtin);
    profile.customPresetId = 'gone';
    expect(baselineFor(profile, [], builtin)).toBe(builtin);

    const preset: CustomPreset = {
      id: 'mine',
      name: 'Mine',
      scope: 'global',
      config: baseSandbox(),
    };
    preset.config.network.allowedDomains = ['mine.example:443'];
    profile.customPresetId = 'mine';
    expect(baselineFor(profile, [preset], builtin)).toBe(preset.config);
  });

  it('resetField restores the baseline value', () => {
    const baseline = baseSandbox();
    const current = JSON.parse(JSON.stringify(baseline)) as SandboxRuntimeConfig;
    current.capabilities!.gpu = true;
    current.network.allowedDomains.push('extra.com:443');
    const profile = sampleProfile(current);

    resetField(profile, 'cap.gpu', baseline);
    resetField(profile, 'net.allowed', baseline);

    expect(profile.sandbox.capabilities!.gpu).toBe(false);
    expect(profile.sandbox.network.allowedDomains).toEqual(['example.com:443']);
    expect(diffSandbox(profile.sandbox, baseline).size).toBe(0);
  });

  it('resetting net.allowed keeps inference server rules', () => {
    const ollama = { serverId: 'ollama', host: 'localhost', port: 11434 };
    const baseline = baseSandbox();
    baseline.network.allowedDomains = ['localhost:8080', '127.0.0.1:8080', '[::1]:8080'];
    const current = JSON.parse(JSON.stringify(baseline)) as SandboxRuntimeConfig;
    current.network.allowedDomains = ['localhost:8080', 'user-added.com:443'];
    const profile = sampleProfile(current);
    profile.inferenceServers = [ollama];

    resetField(profile, 'net.allowed', baseline);

    // Baseline loopback trio replaced by the selected server's rules, not dropped.
    expect(profile.sandbox.network.allowedDomains).toEqual(inferenceRules(ollama));
    expect(diffSandbox(profile.sandbox, baseline, [ollama]).size).toBe(0);
  });

  it('diffs and resets macOS Seatbelt flags and allowMachLookup', () => {
    const baseline = baseSandbox();
    const current = JSON.parse(JSON.stringify(baseline)) as SandboxRuntimeConfig;
    current.allowBrowserProcess = true;
    current.allowAppleEvents = true;
    current.allowProcessSignals = true;
    current.enableWeakerNetworkIsolation = true;
    current.network.allowMachLookup = ['com.apple.pasteboard.1'];

    const changed = diffSandbox(current, baseline);
    expect(changed.has('mac.allowBrowserProcess')).toBe(true);
    expect(changed.has('mac.allowAppleEvents')).toBe(true);
    expect(changed.has('mac.allowProcessSignals')).toBe(true);
    expect(changed.has('mac.enableWeakerNetworkIsolation')).toBe(true);
    expect(changed.has('net.allowMachLookup')).toBe(true);

    const profile = sampleProfile(current);
    for (const key of [
      'mac.allowBrowserProcess',
      'mac.allowAppleEvents',
      'mac.allowProcessSignals',
      'mac.enableWeakerNetworkIsolation',
      'net.allowMachLookup',
    ] as const) {
      resetField(profile, key, baseline);
    }
    expect(diffSandbox(profile.sandbox, baseline).size).toBe(0);
  });
});