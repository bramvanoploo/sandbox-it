<script lang="ts">
  import { AlertTriangle, Check, Cpu, Folder, Globe } from '@lucide/svelte';
  import Badge from '$lib/components/ui/badge/Badge.svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import { profilesApi } from '$lib/api/profiles';
  import { sessionsApi } from '$lib/api/sessions';
  import type { AppProfile, CategoryDefinition, PresetDefinition } from '$lib/types/profile';
  import { entryPath } from '$lib/utils';

  interface Props {
    profile: AppProfile;
    category: CategoryDefinition | undefined;
    isLinux: boolean;
    isRunning: boolean;
    onUpdated: (profile: AppProfile) => void;
    onNavigateTab: (tab: 'permissions' | 'prompts' | 'activity' | 'launch') => void;
  }

  let { profile, category, isLinux, isRunning, onUpdated, onNavigateTab }: Props = $props();

  let pendingPreset = $state<PresetDefinition | null>(null);
  let applying = $state(false);
  let applyError = $state<string | null>(null);

  const networkSummary = $derived.by(() => {
    if (profile.sandbox.network.disabled) {
      return 'Open internet access';
    }
    const count = profile.sandbox.network.allowedDomains.length;
    if (count === 0) return 'Offline (no internet)';
    return `${count} allowed ${count === 1 ? 'site/host' : 'sites/hosts'}`;
  });

  const filesSummary = $derived.by(() => {
    const folders = profile.sandbox.filesystem.allowWrite
      .map(entryPath)
      .filter((p) => p !== '/tmp');
    if (folders.length === 0) return 'Read-only (/tmp only)';
    if (folders.length === 1) return folders[0];
    return `${folders[0]} + ${folders.length - 1} more`;
  });

  const hardwareSummary = $derived.by(() => {
    const c = profile.sandbox.capabilities;
    if (!c) return 'Headless (no hardware)';
    const active: string[] = [];
    if (c.display) active.push('Display');
    if (c.audioPlayback) active.push('Speakers');
    if (c.audioCapture) active.push('Mic');
    if (c.videoCapture) active.push('Camera');
    if (c.pty) active.push('Terminal');
    return active.length > 0 ? active.join(', ') : 'Headless (no hardware)';
  });

  const showAudioSeparableWarning = $derived.by(() => {
    if (!isLinux) return false;
    const c = profile.sandbox.capabilities;
    if (!c) return false;
    return c.audioPlayback !== c.audioCapture;
  });

  async function applyPreset(preset: PresetDefinition) {
    applying = true;
    applyError = null;
    try {
      const updated = isRunning
        ? await sessionsApi.restartWithPreset(profile.id, profile.category, preset.id)
        : await profilesApi.applyPreset(profile.id, profile.category, preset.id, false);
      pendingPreset = null;
      onUpdated(updated);
    } catch (err) {
      applyError = err instanceof Error ? err.message : String(err);
    } finally {
      applying = false;
    }
  }

  function handlePresetClick(preset: PresetDefinition) {
    if (preset.id === profile.presetId && !profile.customized) return;
    if (profile.customized || isRunning) {
      pendingPreset = preset;
    } else {
      void applyPreset(preset);
    }
  }
</script>

<div class="space-y-4">
  <!-- Plain-English Summary -->
  <div class="grid grid-cols-1 sm:grid-cols-3 gap-2.5">
    <Card class="p-3 space-y-1">
      <div class="flex items-center gap-1.5 text-xs font-medium text-muted-foreground">
        <Folder class="size-3.5" />
        Files & Folders
      </div>
      <p class="text-xs font-medium truncate" title={filesSummary}>{filesSummary}</p>
    </Card>

    <Card class="p-3 space-y-1">
      <div class="flex items-center gap-1.5 text-xs font-medium text-muted-foreground">
        <Globe class="size-3.5" />
        Network
      </div>
      <p class="text-xs font-medium truncate">{networkSummary}</p>
    </Card>

    <Card class="p-3 space-y-1">
      <div class="flex items-center gap-1.5 text-xs font-medium text-muted-foreground">
        <Cpu class="size-3.5" />
        Hardware
      </div>
      <p class="text-xs font-medium truncate" title={hardwareSummary}>{hardwareSummary}</p>
    </Card>
  </div>

  {#if showAudioSeparableWarning}
    <div
      class="rounded-lg border border-amber-500/30 bg-amber-500/10 p-3 text-xs text-amber-800 dark:text-amber-300 flex items-start gap-2"
    >
      <AlertTriangle class="size-4 shrink-0 mt-0.5" />
      <div>
        <p class="font-medium">Linux audio playback and recording share the same sound server</p>
        <p class="opacity-90 mt-0.5">
          On PipeWire/PulseAudio, enabling either speaker output or microphone input allows access
          to the shared audio socket.
        </p>
      </div>
    </div>
  {/if}

  <!-- Protection Level Presets -->
  {#if category}
    <Card class="p-4 space-y-3">
      <div class="flex items-center justify-between gap-2">
        <div>
          <h3 class="text-sm font-semibold">Protection Level</h3>
          <p class="text-xs text-muted-foreground">
            {category.label} presets — pick one to set safe permissions in one click.
          </p>
        </div>
        <Button variant="ghost" size="sm" onclick={() => onNavigateTab('permissions')}>
          Customize details…
        </Button>
      </div>

      {#if pendingPreset}
        <div
          class="rounded-md border border-amber-500/40 bg-amber-500/10 p-3 flex flex-col sm:flex-row sm:items-center justify-between gap-2"
        >
          <p class="text-xs">
            {#if isRunning && profile.customized}
              Switching to <strong>{pendingPreset.label}</strong> will restart {profile.name} and
              replace your custom permissions.
            {:else if isRunning}
              Switching to <strong>{pendingPreset.label}</strong> will restart {profile.name} to
              apply the new sandbox boundaries.
            {:else}
              Switching to <strong>{pendingPreset.label}</strong> will replace your custom
              permissions.
            {/if}
          </p>
          <div class="flex items-center gap-1.5 shrink-0">
            <Button
              variant="outline"
              size="sm"
              onclick={() => (pendingPreset = null)}
              disabled={applying}
            >
              Keep Current
            </Button>
            <Button
              size="sm"
              onclick={() => pendingPreset && applyPreset(pendingPreset)}
              disabled={applying}
            >
              {isRunning ? `Restart with ${pendingPreset.label}` : `Switch to ${pendingPreset.label}`}
            </Button>
          </div>
        </div>
      {/if}

      {#if applyError}
        <div
          class="rounded-md border border-destructive/30 bg-destructive/10 p-2.5 text-xs text-destructive"
        >
          {applyError}
        </div>
      {/if}

      <div class="space-y-2">
        {#each category.presets as preset (preset.id)}
          {@const isActive = profile.presetId === preset.id && !profile.customized}
          <button
            type="button"
            disabled={applying}
            onclick={() => handlePresetClick(preset)}
            class="w-full text-left rounded-lg border p-3 space-y-1 transition-colors cursor-pointer disabled:opacity-60 {isActive
              ? 'border-primary bg-primary/10'
              : 'border-border bg-background/50 hover:bg-accent/50'}"
          >
            <div class="flex items-center justify-between gap-2">
              <div class="flex items-center gap-2">
                <span class="text-xs font-semibold">{preset.label}</span>
                {#if preset.recommended}
                  <Badge variant="success">Recommended</Badge>
                {/if}
                {#if isActive}
                  <Badge variant="default">
                    <Check class="size-3" />
                    Active
                  </Badge>
                {/if}
              </div>
              <Badge variant="outline" class="capitalize">{preset.protectionLevel}</Badge>
            </div>
            <p class="text-xs text-muted-foreground">{preset.summary}</p>
          </button>
        {/each}
      </div>
    </Card>
  {/if}
</div>
