import { describe, expect, it } from 'vitest';

import {
  baselineFor,
  describeChanges,
  diffSandbox,
  matchingCustomPreset,
  matchingPresetId,
  ownDirsOf,
  resetField,
} from './preset-diff';
import { inferenceRules } from './inference';
import type {
  AppProfile,
  CustomPreset,
  PresetDefinition,
  SandboxRuntimeConfig,
} from '$lib/types/profile';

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

const cloneSandbox = (s: SandboxRuntimeConfig): SandboxRuntimeConfig =>
  JSON.parse(JSON.stringify(s)) as SandboxRuntimeConfig;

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
    const current = cloneSandbox(baseline);
    current.capabilities!.gpu = true;
    current.network.allowedDomains.push('other.com:443');

    const changed = diffSandbox({ sandbox: current, baseline });
    expect(changed).toEqual(new Set(['cap.gpu', 'net.allowed']));
  });

  it('flags and resets telemetry.filesystem', () => {
    const baseline = baseSandbox();
    const current = cloneSandbox(baseline);
    current.telemetry = { filesystem: false };

    expect(diffSandbox({ sandbox: current, baseline }).has('telemetry.filesystem')).toBe(true);

    const profile = sampleProfile(current);
    resetField(profile, 'telemetry.filesystem', baseline);
    expect(profile.sandbox.telemetry).toBeUndefined();
    expect(diffSandbox({ sandbox: profile.sandbox, baseline }).size).toBe(0);
  });

  it('inference picks are not modified', () => {
    const ollama = { serverId: 'ollama', host: '127.0.0.1', port: 11434 };
    const baseline = baseSandbox();
    baseline.network.allowedDomains = ['localhost:8080', '127.0.0.1:8080', '[::1]:8080'];
    const current = cloneSandbox(baseline);
    current.network.allowedDomains = inferenceRules(ollama);

    expect(diffSandbox({ sandbox: current, baseline, inference: [ollama] }).size).toBe(0);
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
    const current = cloneSandbox(baseline);
    current.capabilities!.gpu = true;
    current.network.allowedDomains.push('extra.com:443');
    const profile = sampleProfile(current);

    resetField(profile, 'cap.gpu', baseline);
    resetField(profile, 'net.allowed', baseline);

    expect(profile.sandbox.capabilities!.gpu).toBe(false);
    expect(profile.sandbox.network.allowedDomains).toEqual(['example.com:443']);
    expect(diffSandbox({ sandbox: profile.sandbox, baseline }).size).toBe(0);
  });

  it('resetting net.allowed keeps inference server rules', () => {
    const ollama = { serverId: 'ollama', host: 'localhost', port: 11434 };
    const baseline = baseSandbox();
    baseline.network.allowedDomains = ['localhost:8080', '127.0.0.1:8080', '[::1]:8080'];
    const current = cloneSandbox(baseline);
    current.network.allowedDomains = ['localhost:8080', 'user-added.com:443'];
    const profile = sampleProfile(current);
    profile.inferenceServers = [ollama];

    resetField(profile, 'net.allowed', baseline);

    // Baseline loopback trio replaced by the selected server's rules, not dropped.
    expect(profile.sandbox.network.allowedDomains).toEqual(inferenceRules(ollama));
    expect(diffSandbox({ sandbox: profile.sandbox, baseline, inference: [ollama] }).size).toBe(0);
  });

  it('diffs and resets macOS Seatbelt flags and allowMachLookup', () => {
    const baseline = baseSandbox();
    const current = cloneSandbox(baseline);
    current.allowBrowserProcess = true;
    current.allowAppleEvents = true;
    current.allowProcessSignals = true;
    current.enableWeakerNetworkIsolation = true;
    current.network.allowMachLookup = ['com.apple.pasteboard.1'];

    const changed = diffSandbox({ sandbox: current, baseline });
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
    expect(diffSandbox({ sandbox: profile.sandbox, baseline }).size).toBe(0);
  });

  it('a plain→literal fs tweak is flagged and described', () => {
    const baseline = baseSandbox();
    const current = cloneSandbox(baseline);
    current.filesystem.allowWrite = [{ path: '~/Music', literal: true }];

    const changed = diffSandbox({ sandbox: current, baseline });
    expect(changed.has('fs.allowWrite')).toBe(true);
    const [only] = describeChanges({ sandbox: current, baseline }).filter(
      (c) => c.label === 'Can edit',
    );
    expect(only.detail).toContain('+ ~/Music (literal)');
    expect(only.detail).toContain('− ~/Music');
  });
});

describe('describeChanges', () => {
  it('describes toggle and list changes with values', () => {
    const baseline = baseSandbox();
    const current = cloneSandbox(baseline);
    current.capabilities!.gpu = true;
    current.network.allowedDomains.push('other.com:443');
    current.telemetry = { filesystem: false };

    const changes = describeChanges({ sandbox: current, baseline });
    expect(changes).toContainEqual({
      area: 'hardware',
      label: 'GPU Acceleration',
      detail: ['off → on'],
    });
    expect(changes).toContainEqual({
      area: 'network',
      label: 'Allowed websites',
      detail: ['+ other.com:443'],
    });
    expect(changes).toContainEqual({
      area: 'hardware',
      label: 'File-block telemetry',
      detail: ['on → off'],
    });
  });

  it('inference picks are not described', () => {
    const ollama = { serverId: 'ollama', host: '127.0.0.1', port: 11434 };
    const baseline = baseSandbox();
    baseline.network.allowedDomains = ['localhost:8080', '127.0.0.1:8080', '[::1]:8080'];
    const current = cloneSandbox(baseline);
    current.network.allowedDomains = inferenceRules(ollama);

    expect(describeChanges({ sandbox: current, baseline, inference: [ollama] })).toEqual([]);
  });

  it('caps list details at three entries', () => {
    const baseline = baseSandbox();
    const current = cloneSandbox(baseline);
    current.network.allowedDomains = [
      ...baseline.network.allowedDomains,
      'a.com:443',
      'b.com:443',
      'c.com:443',
      'd.com:443',
      'e.com:443',
    ];

    const [only] = describeChanges({ sandbox: current, baseline }).filter(
      (c) => c.label === 'Allowed websites',
    );
    expect(only.detail).toEqual(['+ a.com:443', '+ b.com:443', '+ c.com:443', '+2 more']);
  });

  it('describes credential entries as path/name: mode', () => {
    const baseline = baseSandbox();
    const current = cloneSandbox(baseline);
    current.credentials = { files: [{ path: '~/.aws/credentials', mode: 'mask' }] };

    const [only] = describeChanges({ sandbox: current, baseline }).filter(
      (c) => c.label === 'Credential files',
    );
    expect(only.detail).toEqual(['+ ~/.aws/credentials: mask']);
  });
});

describe('matchingPresetId', () => {
  const presets: PresetDefinition[] = [
    { id: 'a', label: 'A', summary: '', protectionLevel: 'strict', recommended: false },
    { id: 'b', label: 'B', summary: '', protectionLevel: 'balanced', recommended: false },
  ];

  it('returns the preset the config equals exactly', () => {
    const a = baseSandbox();
    const b = cloneSandbox(a);
    b.network.allowedDomains = ['example.com:443', 'extra.com:443'];

    expect(matchingPresetId(presets, { a, b }, { sandbox: b, baseline: b })).toBe('b');
    expect(matchingPresetId(presets, { a, b }, { sandbox: a, baseline: a })).toBe('a');
    expect(matchingPresetId(presets, { a }, { sandbox: b, baseline: b })).toBeNull();
  });

  it('ignores inference-derived loopback rules', () => {
    const ollama = { serverId: 'ollama', host: '127.0.0.1', port: 11434 };
    const a = baseSandbox();
    a.network.allowedDomains = ['localhost:8080', '127.0.0.1:8080', '[::1]:8080'];
    const current = cloneSandbox(a);
    current.network.allowedDomains = inferenceRules(ollama);

    expect(
      matchingPresetId(presets, { a }, { sandbox: current, baseline: current, inference: [ollama] }),
    ).toBe('a');
  });
});

describe('matchingCustomPreset', () => {
  it('returns the preset the config equals exactly', () => {
    const a = baseSandbox();
    const b = cloneSandbox(a);
    b.network.allowedDomains = ['example.com:443', 'extra.com:443'];
    const pa: CustomPreset = { id: 'a', name: 'A', scope: 'global', config: a };
    const pb: CustomPreset = { id: 'b', name: 'B', scope: 'global', config: b };

    expect(matchingCustomPreset([pa, pb], { sandbox: b, baseline: b })?.id).toBe('b');
    expect(matchingCustomPreset([pb, pa], { sandbox: a, baseline: a })?.id).toBe('a');
    expect(matchingCustomPreset([pa], { sandbox: b, baseline: b })).toBeNull();
  });

  it('returns null for an empty list', () => {
    expect(matchingCustomPreset([], { sandbox: baseSandbox(), baseline: baseSandbox() })).toBeNull();
  });

  it('inference-derived loopback rules are not modifications', () => {
    const ollama = { serverId: 'ollama', host: '127.0.0.1', port: 11434 };
    const presetConfig = baseSandbox();
    presetConfig.network.allowedDomains = [];
    const current = cloneSandbox(presetConfig);
    current.network.allowedDomains = inferenceRules(ollama);
    const preset: CustomPreset = { id: 'mine', name: 'Mine', scope: 'global', config: presetConfig };

    expect(
      matchingCustomPreset([preset], { sandbox: current, baseline: current, inference: [ollama] })
        ?.id,
    ).toBe('mine');
  });
});

describe('ownDataDirs handling', () => {
  it('ignores ownDataDirs in diffSandbox, describeChanges, and preset matching', () => {
    const baseline = baseSandbox();
    baseline.filesystem.denyWrite = ['.env', '~/.config/MyApp'];
    const current = cloneSandbox(baseline);
    current.filesystem.allowWrite = [...baseline.filesystem.allowWrite, '~/.config/MyApp'];
    current.filesystem.denyWrite = ['.env'];
    const ownDataDirs = ownDirsOf({
      ownDataDirs: ['~/.config/MyApp'],
      ownDataDirsResolved: ['/home/u/.config/MyApp'],
    });
    const ctx = { sandbox: current, baseline, ownDataDirs };

    expect(diffSandbox(ctx).size).toBe(0);
    expect(describeChanges(ctx)).toEqual([]);
    const presets: PresetDefinition[] = [
      { id: 'a', label: 'A', summary: '', protectionLevel: 'balanced', recommended: false },
    ];
    expect(matchingPresetId(presets, { a: baseline }, ctx)).toBe('a');
    const custom: CustomPreset = { id: 'c', name: 'C', scope: 'global', config: baseline };
    expect(matchingCustomPreset([custom], ctx)?.id).toBe('c');
  });

  it('resetField preserves ownDataDirs in allowWrite and strips them from denyWrite/denyRead', () => {
    const baseline = baseSandbox();
    baseline.filesystem.denyWrite = ['.env', '~/.config/MyApp'];
    baseline.filesystem.denyRead = ['~/.ssh', '/home/u/.config/MyApp'];
    const current = cloneSandbox(baseline);
    current.filesystem.allowWrite = [
      ...baseline.filesystem.allowWrite,
      '~/.config/MyApp',
      { path: '/tmp/dir[1]', literal: true },
      '/tmp/user-extra',
    ];
    const profile = sampleProfile(current);
    profile.ownDataDirs = ['~/.config/MyApp', '/tmp/dir[1]'];
    profile.ownDataDirsResolved = ['/home/u/.config/MyApp'];

    resetField(profile, 'fs.allowWrite', baseline);
    expect(profile.sandbox.filesystem.allowWrite).toContain('~/.config/MyApp');
    expect(profile.sandbox.filesystem.allowWrite).toContainEqual({
      path: '/tmp/dir[1]',
      literal: true,
    });
    expect(profile.sandbox.filesystem.allowWrite).not.toContain('/tmp/user-extra');

    resetField(profile, 'fs.denyWrite', baseline);
    expect(profile.sandbox.filesystem.denyWrite).toEqual(['.env']);

    resetField(profile, 'fs.denyRead', baseline);
    expect(profile.sandbox.filesystem.denyRead).toEqual(['~/.ssh']);
  });
});

describe('describeChanges details', () => {
  it('describes toggle directions, inverted protection, removals and truncation', () => {
    const current = cloneSandbox(baseSandbox());
    current.network.disabled = true;
    current.filesystem.disabled = true;
    current.network.allowedDomains = [`${'a'.repeat(45)}.com:443`];
    const descriptions = describeChanges({ sandbox: current, baseline: baseSandbox() });

    expect(descriptions.find((d) => d.label === 'Open internet')?.detail).toEqual(['off → on']);
    // fs.disabled is inverted: protection on (baseline) → off (current).
    expect(descriptions.find((d) => d.label === 'Filesystem protection')?.detail).toEqual(['on → off']);
    const allowed = descriptions.find((d) => d.label === 'Allowed websites')?.detail ?? [];
    expect(allowed.some((d) => d.startsWith('+'))).toBe(true);
    expect(allowed).toContain('− example.com:443');
    expect(allowed.some((d) => d.endsWith('…'))).toBe(true);
  });
});