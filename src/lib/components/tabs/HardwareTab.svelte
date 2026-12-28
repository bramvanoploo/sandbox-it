<script lang="ts">
  import { Plus, Trash2 } from '@lucide/svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import Input from '$lib/components/ui/input/Input.svelte';
  import Switch from '$lib/components/ui/switch/Switch.svelte';
  import ModifiedField from '$lib/components/ModifiedField.svelte';
  import { degradedCapabilities, requiredCapabilities } from '$lib/app-compat';
  import { diffSandbox, ownDirsOf } from '$lib/preset-diff';
  import type { SandboxFieldKey } from '$lib/preset-diff';
  import type { AppProfile, CapabilitiesConfig, SandboxRuntimeConfig } from '$lib/types/profile';
  import { cloneProfile, persistProfile, resetSandboxField, withFileTelemetry } from './profile-edit';

  interface Props {
    profile: AppProfile;
    expertMode: boolean;
    isMacOS?: boolean;
    baseline: SandboxRuntimeConfig;
    onUpdated: (profile: AppProfile) => void;
  }

  let { profile, expertMode, isMacOS = false, baseline, onUpdated }: Props = $props();

  let saving = $state(false);
  let saveError = $state<string | null>(null);
  let newDevicePath = $state('');

  const changed = $derived(
    diffSandbox({
      sandbox: profile.sandbox,
      baseline,
      inference: profile.inferenceServers,
      ownDataDirs: ownDirsOf(profile),
    }),
  );

  /** File-block telemetry in the Activity log (default on; runtime telemetry.filesystem). */
  const telemetryOn = $derived(profile.sandbox.telemetry?.filesystem ?? true);

  /** Capabilities that outright break this app when off (locked while on; warned when off). */
  const required = $derived(new Map(requiredCapabilities(profile).map((r) => [r.key, r.reason])));
  /** Degrade-only capabilities currently off (advisory note, never locked). */
  const degraded = $derived(new Map(degradedCapabilities(profile).map((d) => [d.key, d.note])));

  const capabilitiesMeta = $derived(
    (
      [
        {
          key: 'display',
          label: 'Display & Windows',
          subtitle: isMacOS
            ? 'Show graphical windows on macOS.'
            : 'Show graphical windows on Wayland or X11.',
        },
        {
          key: 'gpu',
          label: 'GPU Acceleration',
          subtitle: isMacOS
            ? 'Allow hardware graphics rendering (Metal).'
            : 'Allow hardware graphics rendering (/dev/dri).',
        },
        {
          key: 'audioPlayback',
          label: 'Audio Output (Speakers)',
          subtitle: 'Play sound through your speakers or headphones.',
        },
        {
          key: 'audioCapture',
          label: 'Microphone (Audio Input)',
          subtitle: 'Record audio from microphones and audio interfaces.',
        },
        {
          key: 'videoCapture',
          label: 'Camera (Video Input)',
          subtitle: isMacOS
            ? 'Access connected cameras (macOS TCC prompt applies).'
            : 'Access connected webcams (/dev/video*).',
        },
        ...(isMacOS
          ? []
          : [
              {
                key: 'desktopPortals' as const,
                label: 'Desktop Portals & File Pickers',
                subtitle: 'Let the app open native file dialogs and links via D-Bus.',
              },
            ]),
        {
          key: 'clipboard',
          label: 'Clipboard',
          subtitle: 'Copy and paste between this app and the desktop.',
        },
        {
          key: 'pty',
          label: 'Terminal (PTY)',
          subtitle: 'Allow interactive terminal prompts and text-UI rendering.',
        },
      ] satisfies Array<{
        key: keyof CapabilitiesConfig;
        label: string;
        subtitle: string;
      }>
    ),
  );

  type MacFlagKey =
    | 'allowBrowserProcess'
    | 'allowAppleEvents'
    | 'allowProcessSignals'
    | 'enableWeakerNetworkIsolation';

  const macOptionsMeta: Array<{
    key: MacFlagKey;
    label: string;
    subtitle: string;
    expert?: boolean;
  }> = [
    {
      key: 'allowBrowserProcess',
      label: 'Browser / Electron process support',
      subtitle:
        'Grants Chromium/Electron/Firefox Mach, IOKit, and shared-memory rules under Seatbelt.',
    },
    {
      key: 'allowAppleEvents',
      label: 'Apple Events & open links',
      subtitle: 'Allow Apple Events and open / lsopen (e.g. opening links in your browser).',
    },
    {
      key: 'enableWeakerNetworkIsolation',
      label: 'System TLS / configd lookup',
      subtitle:
        'Enables enableWeakerNetworkIsolation (trustd.agent / configd) for apps needing system cert verification.',
      expert: true,
    },
    {
      key: 'allowProcessSignals',
      label: 'Cross-sandbox process signals',
      subtitle:
        'Allow sending POSIX signals to processes outside this sandbox (allowProcessSignals).',
      expert: true,
    },
  ];

  async function toggleMacFlag(key: MacFlagKey, checked: boolean) {
    const next = cloneProfile(profile);
    if (checked) {
      next.sandbox[key] = true;
    } else {
      delete next.sandbox[key];
    }
    await persist(next);
  }

  async function toggleFileTelemetry(checked: boolean) {
    await persist(withFileTelemetry(profile, checked));
  }

  async function persist(mutated: AppProfile) {
    saving = true;
    saveError = null;
    try {
      onUpdated(await persistProfile(mutated, undefined, profile));
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    } finally {
      saving = false;
    }
  }

  async function resetAction(key: SandboxFieldKey) {
    saving = true;
    saveError = null;
    try {
      onUpdated(await resetSandboxField(profile, key, baseline));
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    } finally {
      saving = false;
    }
  }

  async function toggleCapability(key: keyof CapabilitiesConfig, checked: boolean) {
    const next = cloneProfile(profile);
    const caps: CapabilitiesConfig = next.sandbox.capabilities ?? {
      display: false,
      gpu: false,
      audioPlayback: false,
      audioCapture: false,
      videoCapture: false,
      desktopPortals: false,
      clipboard: false,
      pty: false,
    };
    caps[key] = checked;
    next.sandbox.capabilities = caps;
    await persist(next);
  }

  async function addDevicePath() {
    const path = newDevicePath.trim();
    if (!path) return;
    if (!path.startsWith('/dev/')) {
      saveError = 'Device paths must start with /dev/.';
      return;
    }
    const next = cloneProfile(profile);
    const list = next.sandbox.filesystem.allowDevices ?? [];
    if (!list.includes(path)) {
      list.push(path);
      next.sandbox.filesystem.allowDevices = list;
    }
    newDevicePath = '';
    await persist(next);
  }

  async function removeDevicePath(path: string) {
    const next = cloneProfile(profile);
    next.sandbox.filesystem.allowDevices = (next.sandbox.filesystem.allowDevices ?? []).filter(
      (p) => p !== path,
    );
    await persist(next);
  }
</script>

<div class="space-y-4">
  {#if saveError}
    <div
      class="rounded-md border border-destructive/30 bg-destructive/10 p-2.5 text-xs text-destructive"
    >
      {saveError}
    </div>
  {/if}

  <Card class="p-4 space-y-3">
    <div>
      <h3 class="text-sm font-semibold">Hardware & devices</h3>
      <p class="text-xs text-muted-foreground">
        Device and desktop capabilities granted to this application.
      </p>
    </div>

    <div class="divide-y divide-border rounded-md border border-border bg-muted/60">
      {#each capabilitiesMeta as item (item.key)}
        {@const checked = profile.sandbox.capabilities?.[item.key] ?? false}
        {@const fieldKey = `cap.${item.key}` as SandboxFieldKey}
        {@const lock = checked ? required.get(item.key) : undefined}
        {@const note = checked ? undefined : degraded.get(item.key)}
        <div class="flex items-center justify-between gap-4 px-3 py-2.5">
          <div class="min-w-0">
            <p class="text-xs font-medium">{item.label}</p>
            <p class="text-[11px] text-muted-foreground">{item.subtitle}</p>
            {#if required.has(item.key) && !checked}
              <p class="text-[11px] text-destructive">Breaks this app — enable it.</p>
            {:else if note}
              <p class="text-[11px] text-muted-foreground">{note}</p>
            {/if}
          </div>
          <div class="flex items-center gap-2 shrink-0">
            {#if changed.has(fieldKey)}
              <ModifiedField onReset={() => resetAction(fieldKey)} disabled={saving} />
            {/if}
            <Switch
              aria-label={item.label}
              {checked}
              disabled={saving || lock !== undefined}
              title={lock}
              onchange={(nextVal) => toggleCapability(item.key, nextVal)}
            />
          </div>
        </div>
      {/each}
    </div>
  </Card>

  {#if isMacOS}
    <Card class="p-4 space-y-3">
      <div>
        <h3 class="text-sm font-semibold">macOS Seatbelt options</h3>
        <p class="text-xs text-muted-foreground">
          Extra macOS permissions needed by browsers and apps that talk to other apps.
        </p>
      </div>
      <div class="divide-y divide-border rounded-md border border-border bg-muted/60">
        {#each macOptionsMeta.filter((item) => !item.expert || expertMode) as item (item.key)}
          {@const fieldKey = `mac.${item.key}` as SandboxFieldKey}
          <div class="flex items-center justify-between gap-4 px-3 py-2.5">
            <div class="min-w-0">
              <p class="text-xs font-medium">{item.label}</p>
              <p class="text-[11px] text-muted-foreground">{item.subtitle}</p>
            </div>
            <div class="flex items-center gap-2 shrink-0">
              {#if changed.has(fieldKey)}
                <ModifiedField onReset={() => resetAction(fieldKey)} disabled={saving} />
              {/if}
              <Switch
                aria-label={item.label}
                checked={profile.sandbox[item.key] ?? false}
                disabled={saving}
                onchange={(nextVal) => toggleMacFlag(item.key, nextVal)}
              />
            </div>
          </div>
        {/each}
      </div>
    </Card>
  {/if}

  {#if expertMode && !isMacOS}
    <Card class="p-4 space-y-3">
      <div>
        <div class="flex items-center justify-between gap-2">
          <h3 class="text-sm font-semibold">Expert device paths</h3>
          {#if changed.has('fs.allowDevices')}
            <ModifiedField onReset={() => resetAction('fs.allowDevices')} disabled={saving} />
          {/if}
        </div>
        <p class="text-[11px] text-muted-foreground">
          Linux only: extra device nodes the app may use beyond the switches above.
        </p>
      </div>

      <form
        class="flex items-center gap-1.5"
        onsubmit={(e) => {
          e.preventDefault();
          void addDevicePath();
        }}
      >
        <Input bind:value={newDevicePath} placeholder="/dev/snd" class="font-mono" />
        <Button type="submit" variant="outline" size="sm" disabled={saving || !newDevicePath.trim()}>
          <Plus class="size-3.5" />
          Add
        </Button>
      </form>

      {#if (profile.sandbox.filesystem.allowDevices?.length ?? 0) > 0}
        <div class="divide-y divide-border rounded-md border border-border bg-muted/60">
          {#each profile.sandbox.filesystem.allowDevices ?? [] as path (path)}
            <div class="flex items-center justify-between gap-2 px-3 py-1.5">
              <span class="text-xs font-mono truncate">{path}</span>
              <Button
                variant="ghost"
                size="icon"
                aria-label="Remove device path"
                onclick={() => removeDevicePath(path)}
                disabled={saving}
              >
                <Trash2 class="size-3.5 text-muted-foreground" />
              </Button>
            </div>
          {/each}
        </div>
      {/if}
    </Card>
  {/if}

  {#if expertMode}
    <Card class="p-4 space-y-3">
      <div class="flex items-center justify-between gap-2">
        <h3 class="text-sm font-semibold">File activity telemetry</h3>
        {#if changed.has('telemetry.filesystem')}
          <ModifiedField onReset={() => resetAction('telemetry.filesystem')} disabled={saving} />
        {/if}
      </div>
      <div class="flex items-center justify-between gap-4 rounded-md border border-border bg-muted/60 px-3 py-2.5">
        <div class="min-w-0">
          <p class="text-xs font-medium">Log file-block events</p>
          <p class="text-[11px] text-muted-foreground">
            {telemetryOn
              ? isMacOS
                ? 'Show blocked file reads and writes from this app in the Activity log.'
                : 'Show blocked file writes from this app in the Activity log.'
              : 'Off — file-block events are hidden from the Activity log; network and session events still appear.'}
          </p>
        </div>
        <div class="flex items-center gap-2 shrink-0">
          <Switch
            aria-label="Log file-block events"
            checked={telemetryOn}
            disabled={saving}
            onchange={(nextVal) => toggleFileTelemetry(nextVal)}
          />
        </div>
      </div>
    </Card>
  {/if}
</div>