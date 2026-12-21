<script lang="ts">
  import { untrack } from 'svelte';
  import { AlertTriangle, Check, Cpu, Folder, Globe } from '@lucide/svelte';
  import Badge from '$lib/components/ui/badge/Badge.svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import Input from '$lib/components/ui/input/Input.svelte';
  import Select from '$lib/components/ui/select/Select.svelte';
  import { customPresetsApi } from '$lib/api/custom-presets';
  import { escapeApi, type EscapeHit, type SandboxProcess } from '$lib/api/escape';
  import { profilesApi } from '$lib/api/profiles';
  import { sessionsApi } from '$lib/api/sessions';
  import { diffSandbox } from '$lib/preset-diff';
  import type {
    AppCategory,
    AppProfile,
    CategoryDefinition,
    CustomPreset,
    PresetDefinition,
    SaveCustomPresetInput,
    SandboxRuntimeConfig,
  } from '$lib/types/profile';
  import { entryPath } from '$lib/utils';

  interface Props {
    profile: AppProfile;
    category: CategoryDefinition | undefined;
    categories: CategoryDefinition[];
    isLinux: boolean;
    isRunning: boolean;
    customPresets: CustomPreset[];
    baseline: SandboxRuntimeConfig;
    onUpdated: (profile: AppProfile) => void;
    onNavigateTab: (tab: 'files' | 'prompts' | 'activity' | 'launch') => void;
    onCustomPresetsChanged: () => void;
  }

  let {
    profile,
    category,
    categories,
    isLinux,
    isRunning,
    customPresets,
    baseline,
    onUpdated,
    onNavigateTab,
    onCustomPresetsChanged,
  }: Props = $props();

  let pendingPreset = $state<PresetDefinition | null>(null);
  let applying = $state(false);
  let applyError = $state<string | null>(null);

  let saveName = $state('');
  let saveScope = $state<'category' | 'global'>('category');
  let saving = $state(false);
  let saveError = $state<string | null>(null);
  let pendingCustom = $state<CustomPreset | null>(null);
  let demoteTarget = $state<CustomPreset | null>(null);
  let deleteConfirmId = $state<string | null>(null);
  let manageError = $state<string | null>(null);

  const changed = $derived(diffSandbox(profile.sandbox, baseline, profile.inferenceServers));
  const applicablePresets = $derived(
    customPresets.filter(
      (p) => p.scope === 'global' || (p.scope === 'category' && p.categoryId === profile.category),
    ),
  );
  const basedOn = $derived(customPresets.find((p) => p.id === profile.customPresetId) ?? null);
  const scopeOptions = [
    { value: 'category', label: 'This category' },
    { value: 'global', label: 'Global' },
  ];

  // Switching profiles must not carry over the previous profile's save/demote state.
  $effect(() => {
    void profile.id;
    untrack(() => {
      saveName = '';
      saveScope = 'category';
      saveError = null;
      pendingCustom = null;
      demoteTarget = null;
      deleteConfirmId = null;
      containConfirm = false;
      containError = null;
      containAttempted = false;
      containMessage = null;
      containedOnce = false;
    });
  });

  let escapeHits = $state<EscapeHit[]>([]);
  let sandboxProcesses = $state<SandboxProcess[]>([]);
  let containConfirm = $state(false);
  let containBusy = $state(false);
  let containError = $state<string | null>(null);
  let containAttempted = $state(false);
  let containMessage = $state<string | null>(null);
  // Sticky: keeps the inventory card visible after a successful containment,
  // when the escape banner (and its hits) is gone.
  let containedOnce = $state(false);

  const contain = async () => {
    containBusy = true;
    containError = null;
    containMessage = null;
    try {
      containMessage = await escapeApi.contain(profile.id);
      containAttempted = true;
      containConfirm = false;
      containedOnce = true;
    } catch (err) {
      containError = String(err);
    } finally {
      containBusy = false;
    }
  };

  // Re-checked while running: a backend that starts after launch is still an
  // escape, and the scan is cheap enough to repeat.
  $effect(() => {
    if (!isRunning) {
      escapeHits = [];
      sandboxProcesses = [];
      containMessage = null;
      containedOnce = false;
      return;
    }
    const id = profile.id;
    let cancelled = false;
    const load = () => {
      void escapeApi
        .detect(id)
        .then((hits) => {
          if (cancelled) return;
          escapeHits = hits;
          if (hits.length === 0) {
            // Contained (or the backend went away) — the warning is spent.
            containAttempted = false;
            containConfirm = false;
          }
        })
        .catch(() => {
          if (!cancelled) escapeHits = [];
        });
      void escapeApi
        .processes(id)
        .then((processes) => {
          if (!cancelled) sandboxProcesses = processes;
        })
        .catch(() => {
          if (!cancelled) sandboxProcesses = [];
        });
    };
    load();
    const timer = setInterval(load, 10_000);
    return () => {
      cancelled = true;
      clearInterval(timer);
    };
  });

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
    if (preset.id === profile.presetId && !profile.customized && !profile.customPresetId) return;
    if (profile.customized || profile.customPresetId || isRunning) {
      pendingPreset = preset;
    } else {
      void applyPreset(preset);
    }
  }

  async function saveAsPreset() {
    const name = saveName.trim();
    if (!name) {
      saveError = 'Preset name is required.';
      return;
    }
    saving = true;
    saveError = null;
    try {
      const input: SaveCustomPresetInput = {
        id: basedOn?.id ?? null,
        name,
        scope: saveScope,
        categoryId: saveScope === 'category' ? profile.category : null,
        config: profile.sandbox,
      };
      await customPresetsApi.save(input);
      onCustomPresetsChanged();
      // In-place save: the preset now equals the profile's sandbox → nothing customized.
      if (basedOn) {
        const savedProfile = await profilesApi.saveProfile({ ...profile, customized: false });
        onUpdated(savedProfile);
      }
      saveName = '';
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    } finally {
      saving = false;
    }
  }

  async function applyCustom(preset: CustomPreset) {
    applying = true;
    applyError = null;
    try {
      const updated = isRunning
        ? await sessionsApi.restartWithCustomPreset(profile.id, preset.id)
        : await profilesApi.applyCustomPreset(profile.id, preset.id);
      pendingCustom = null;
      onUpdated(updated);
    } catch (err) {
      applyError = err instanceof Error ? err.message : String(err);
    } finally {
      applying = false;
    }
  }

  function handleCustomClick(preset: CustomPreset) {
    if (preset.id === profile.customPresetId && !profile.customized) return;
    if (profile.customized || isRunning) {
      pendingCustom = preset;
    } else {
      void applyCustom(preset);
    }
  }

  async function managePreset(op: () => Promise<unknown>) {
    manageError = null;
    try {
      await op();
      onCustomPresetsChanged();
    } catch (err) {
      manageError = err instanceof Error ? err.message : String(err);
    }
  }

  function promotePreset(preset: CustomPreset) {
    void managePreset(() => customPresetsApi.promote(preset.id));
  }

  function openDemote(preset: CustomPreset) {
    manageError = null;
    demoteTarget = preset;
  }

  function demotePreset(categoryId: AppCategory) {
    const target = demoteTarget;
    if (!target) return;
    demoteTarget = null;
    void managePreset(() => customPresetsApi.demote(target.id, categoryId));
  }

  function deletePreset(preset: CustomPreset) {
    deleteConfirmId = null;
    void managePreset(() => customPresetsApi.remove(preset.id));
  }
</script>

<div class="space-y-4">
  {#if escapeHits.length > 0}
    <div class="sticky top-0 z-10 bg-background">
      <div
        class="rounded-lg border border-destructive/30 bg-destructive/10 p-3 text-xs text-destructive"
      >
        <div class="flex items-start gap-2">
          <AlertTriangle class="size-4 shrink-0 mt-0.5" />
          <div class="space-y-1.5 flex-1">
            <p class="font-medium">
              {containAttempted
                ? 'Containment not confirmed — these backends are still outside the sandbox'
                : escapeHits.length === 1
                  ? 'Backend runs outside this sandbox'
                  : `${escapeHits.length} backends run outside this sandbox`}
            </p>
            <p class="opacity-90">
              These processes are not contained by this sandbox. Sandboxing this app does not
              restrict them.
            </p>
            <ul class="space-y-0.5 font-mono opacity-90">
              {#each escapeHits as hit (`${hit.pid}:${hit.port}`)}
                <li class="truncate" title={hit.command}>
                  {hit.command} · port {hit.port} · pid {hit.pid}{hit.serviceManaged ? (isLinux ? ' · systemd service' : ' · launchd service') : ''}
                </li>
              {/each}
            </ul>
            {#if containConfirm}
              <p class="opacity-90">
                Containing stops {escapeHits.length === 1 ? 'it' : 'them'} and relaunches this
                session with {escapeHits.length === 1 ? 'it' : 'them'} inside the sandbox. The
                unsandboxed {escapeHits.length === 1 ? 'instance' : 'instances'} cannot be used
                meanwhile.
              </p>
              <div class="flex gap-2 pt-0.5">
                <Button size="sm" variant="destructive" disabled={containBusy} onclick={contain}>
                  {containBusy ? 'Containing…' : 'Stop and contain'}
                </Button>
                <Button
                  size="sm"
                  variant="outline"
                  disabled={containBusy}
                  onclick={() => (containConfirm = false)}
                >
                  Cancel
                </Button>
              </div>
            {:else}
              <div class="pt-0.5">
                <Button size="sm" variant="outline" onclick={() => (containConfirm = true)}>
                  Contain inside sandbox
                </Button>
              </div>
            {/if}
            {#if containError}
              <p class="opacity-90">{containError}</p>
            {/if}
          </div>
        </div>
      </div>
    </div>
  {/if}

  {#if containMessage}
    <p class="text-xs text-muted-foreground">{containMessage}</p>
  {/if}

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

  {#if escapeHits.length > 0 || containedOnce}
    <Card class="p-4 space-y-2">
      <h3 class="text-sm font-semibold">Running inside this sandbox</h3>
      <p class="text-xs text-muted-foreground">
        {sandboxProcesses.length} processes are contained here.
      </p>
      <ul class="space-y-0.5 text-xs font-mono">
        {#each sandboxProcesses as proc (proc.pid)}
          <li class="truncate" title={proc.command}>{proc.command}</li>
        {/each}
      </ul>
    </Card>
  {/if}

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
        <Button variant="ghost" size="sm" onclick={() => onNavigateTab('files')}>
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
              replace your custom permissions. Inference server picks are kept.
            {:else if isRunning}
              Switching to <strong>{pendingPreset.label}</strong> will restart {profile.name} to
              apply the new sandbox boundaries. Inference server picks are kept.
            {:else}
              Switching to <strong>{pendingPreset.label}</strong> will replace your custom
              permissions. Inference server picks are kept.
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
          {@const isActive = profile.presetId === preset.id && !profile.customized && !profile.customPresetId}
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

  <!-- Save Offer -->
  {#if changed.size > 0}
    <Card class="p-4 space-y-3">
      <div>
        <h3 class="text-sm font-semibold">Save as custom preset</h3>
        <p class="text-xs text-muted-foreground">
          These changes differ from {basedOn ? `the ${basedOn.name} preset` : 'the built-in preset'}.
          Save them as a reusable preset.
        </p>
      </div>
      {#if saveError}
        <div
          class="rounded-md border border-destructive/30 bg-destructive/10 p-2.5 text-xs text-destructive"
        >
          {saveError}
        </div>
      {/if}
      <div class="flex flex-col sm:flex-row gap-2">
        <Input bind:value={saveName} placeholder="Preset name" class="flex-1" />
        <Select bind:value={saveScope} options={scopeOptions} class="w-auto shrink-0" />
        <Button onclick={saveAsPreset} disabled={saving}>
          {basedOn ? `Update ${basedOn.name}` : 'Save preset'}
        </Button>
      </div>
    </Card>
  {/if}

  <!-- Custom Presets -->
  {#if customPresets.length > 0}
    <Card class="p-4 space-y-3">
      <div class="flex items-center justify-between gap-2">
        <div>
          <h3 class="text-sm font-semibold">Custom presets</h3>
          <p class="text-xs text-muted-foreground">Saved sandbox configurations for this app.</p>
        </div>
        {#if basedOn}
          <Badge variant="outline">Based on: {basedOn.name}</Badge>
        {/if}
      </div>

      {#if manageError}
        <div
          class="rounded-md border border-destructive/30 bg-destructive/10 p-2.5 text-xs text-destructive"
        >
          {manageError}
        </div>
      {/if}

      {#if pendingCustom}
        <div
          class="rounded-md border border-amber-500/40 bg-amber-500/10 p-3 flex flex-col sm:flex-row sm:items-center justify-between gap-2"
        >
          <p class="text-xs">
            {#if isRunning}
              Applying <strong>{pendingCustom.name}</strong> will restart {profile.name} with the
              preset's sandbox boundaries.
            {:else}
              Applying <strong>{pendingCustom.name}</strong> will replace your current permissions.
            {/if}
          </p>
          <div class="flex items-center gap-1.5 shrink-0">
            <Button
              variant="outline"
              size="sm"
              onclick={() => (pendingCustom = null)}
              disabled={applying}
            >
              Keep Current
            </Button>
            <Button
              size="sm"
              onclick={() => pendingCustom && applyCustom(pendingCustom)}
              disabled={applying}
            >
              {isRunning ? `Restart with ${pendingCustom.name}` : `Apply ${pendingCustom.name}`}
            </Button>
          </div>
        </div>
      {/if}

      {#if applicablePresets.length > 0}
        <div class="space-y-2">
          {#each applicablePresets as preset (preset.id)}
            {@const isActive = preset.id === profile.customPresetId && !profile.customized}
            <button
              type="button"
              disabled={applying}
              onclick={() => handleCustomClick(preset)}
              class="w-full text-left rounded-lg border p-3 transition-colors cursor-pointer disabled:opacity-60 {isActive
                ? 'border-primary bg-primary/10'
                : 'border-border bg-background/50 hover:bg-accent/50'}"
            >
              <div class="flex items-center justify-between gap-2">
                <div class="flex items-center gap-2">
                  <span class="text-xs font-semibold">{preset.name}</span>
                  {#if isActive}
                    <Badge variant="default">
                      <Check class="size-3" />
                      Active
                    </Badge>
                  {/if}
                </div>
                <Badge variant="outline" class="capitalize">
                  {preset.scope === 'global' ? 'Global' : 'Category'}
                </Badge>
              </div>
            </button>
          {/each}
        </div>
      {/if}

      <div class="border-t border-border pt-3 space-y-2">
        <p class="text-xs font-medium text-muted-foreground">Manage presets</p>
        {#each customPresets as preset (preset.id)}
          <div
            class="flex items-center justify-between gap-2 rounded-md border border-border bg-muted/40 px-3 py-2"
          >
            <div class="flex items-center gap-2 min-w-0">
              <span class="text-xs font-medium truncate">{preset.name}</span>
              <Badge variant="outline" class="capitalize shrink-0">
                {preset.scope === 'global' ? 'Global' : 'Category'}
              </Badge>
            </div>
            <div class="flex items-center gap-1 shrink-0">
              {#if preset.scope === 'category'}
                <Button variant="ghost" size="sm" onclick={() => promotePreset(preset)}>
                  Promote
                </Button>
              {:else}
                <Button
                  variant="ghost"
                  size="sm"
                  onclick={() => openDemote(preset)}
                  disabled={demoteTarget === preset}
                >
                  Demote
                </Button>
              {/if}
              {#if deleteConfirmId === preset.id}
                <Button variant="destructive" size="sm" onclick={() => deletePreset(preset)}>
                  Confirm
                </Button>
                <Button variant="ghost" size="sm" onclick={() => (deleteConfirmId = null)}>
                  Cancel
                </Button>
              {:else}
                <Button variant="ghost" size="sm" onclick={() => (deleteConfirmId = preset.id)}>
                  Delete
                </Button>
              {/if}
            </div>
          </div>
          {#if demoteTarget === preset}
            <div class="rounded-md border border-border p-2 space-y-1.5">
              <p class="text-[11px] text-muted-foreground">Limit this preset to which category?</p>
              <div class="flex flex-wrap gap-1.5">
                {#each categories as cat (cat.id)}
                  <Button variant="outline" size="sm" onclick={() => demotePreset(cat.id)}>
                    {cat.label}
                  </Button>
                {/each}
              </div>
              <Button variant="ghost" size="sm" onclick={() => (demoteTarget = null)}>Cancel</Button>
            </div>
          {/if}
        {/each}
      </div>
    </Card>
  {/if}
</div>
