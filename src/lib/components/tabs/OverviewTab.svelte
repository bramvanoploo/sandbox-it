<script lang="ts">
  import { untrack } from 'svelte';
  import { AlertTriangle, Check, Cpu, Folder, Globe } from '@lucide/svelte';
  import Badge from '$lib/components/ui/badge/Badge.svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import Input from '$lib/components/ui/input/Input.svelte';
  import Select from '$lib/components/ui/select/Select.svelte';
  import { customPresetsApi } from '$lib/api/custom-presets';
  import { profilesApi } from '$lib/api/profiles';
  import { sessionsApi } from '$lib/api/sessions';
  import { describeChanges, matchingCustomPreset, matchingPresetId, ownDirsOf } from '$lib/preset-diff';
  import { ownFileConflict, requiredCapabilities } from '$lib/app-compat';
  import type { SandboxCompare } from '$lib/preset-diff';
  import ModifiedPill from '$lib/components/ModifiedPill.svelte';
  import type { ChangeArea } from '$lib/preset-diff';
  import type {
    AppCategory,
    AppProfile,
    BackendDecl,
    CategoryDefinition,
    CustomPreset,
    PresetDefinition,
    SaveCustomPresetInput,
    SandboxRuntimeConfig,
  } from '$lib/types/profile';
  import { entryPath } from '$lib/utils';
  import { saveBackends } from './profile-edit';

  interface Props {
    profile: AppProfile;
    category: CategoryDefinition | undefined;
    categories: CategoryDefinition[];
    isLinux: boolean;
    isRunning: boolean;
    customPresets: CustomPreset[];
    baseline: SandboxRuntimeConfig;
    presetBaselines: Record<string, SandboxRuntimeConfig>;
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
    presetBaselines,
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

  /** Exact match wins over the stored presetId; a custom preset hides the built-in selection. */
  const compare = $derived<SandboxCompare>({
    sandbox: profile.sandbox,
    baseline,
    inference: profile.inferenceServers,
    ownDataDirs: ownDirsOf(profile),
  });
  const matchedBuiltinId = $derived(
    matchingPresetId(category?.presets ?? [], presetBaselines, compare),
  );
  const selectedPresetId = $derived(
    matchedBuiltinId ?? (profile.customPresetId ? null : profile.presetId),
  );
  // The pill counts changes against the selected entry's own config, so an exact match reads
  // "Active" (0) instead of "Modified · N" against the original baseline.
  const selectedChanges = $derived(
    describeChanges({
      sandbox: profile.sandbox,
      baseline: selectedPresetId ? presetBaselines[selectedPresetId] ?? baseline : baseline,
      inference: profile.inferenceServers,
      ownDataDirs: ownDirsOf(profile),
    }),
  );
  /** Stored state of "this preset is actually applied" — what the badge may claim. The
   * highlight shows the selected (matched-or-stored) entry; the badge only claims what was
   * applied, so a guard-suppressed match is never presented as active. */
  function isBuiltinActive(id: string): boolean {
    return profile.presetId === id && !profile.customized && !profile.customPresetId;
  }
  function isCustomActive(id: string): boolean {
    return profile.customPresetId === id && !profile.customized;
  }
  const applicablePresets = $derived(
    customPresets.filter(
      (p) => p.scope === 'global' || (p.scope === 'category' && p.categoryId === profile.category),
    ),
  );

  const matchedCustom = $derived(matchingCustomPreset(applicablePresets, compare));

  // Exact match ⇒ that preset becomes active. Built-in wins over custom. An exact match changes
  // no config values, so even a running sandbox already equals the preset: activate directly,
  // never ask, never restart. Deliberately does not read `applying`/`applyError` — a failed
  // apply must not re-trigger this effect.
  $effect(() => {
    if (pendingPreset || pendingCustom) return;
    // Baselines load async; until they land no built-in match is visible, so a
    // profile matching both a built-in and a custom preset would take the custom
    // one. Wait for the baselines before auto-applying.
    if ((category?.presets.length ?? 0) > 0 && Object.keys(presetBaselines).length === 0) return;
    // The apply commands clear the prompt allow-list; auto-activation must not
    // destroy user data without confirmation, so leave prompt-override profiles alone.
    if (
      profile.prompts.alwaysAllowedNetwork.length > 0 ||
      profile.prompts.alwaysAllowedFilesystem.length > 0
    ) {
      return;
    }
    const builtinId = matchedBuiltinId;
    if (builtinId) {
      if (isBuiltinActive(builtinId)) return;
      const preset = category?.presets.find((p) => p.id === builtinId);
      if (preset) void applyPreset(preset, false);
      return;
    }
    const custom = matchedCustom;
    if (!custom) return;
    if (isCustomActive(custom.id)) return;
    void applyCustom(custom, false);
  });
  const basedOn = $derived(customPresets.find((p) => p.id === profile.customPresetId) ?? null);
  const scopeOptions = [
    { value: 'category', label: 'This category' },
    { value: 'global', label: 'Global' },
  ];
  const AREA_ORDER: ChangeArea[] = ['files', 'network', 'hardware', 'credentials'];
  const AREA_LABELS: Record<ChangeArea, string> = {
    files: 'Files',
    network: 'Network',
    hardware: 'Hardware',
    credentials: 'Credentials',
  };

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
      newBackendName = '';
      newBackendCommand = '';
      backendsBusy = false;
      backendsError = null;
    });
  });

  let newBackendName = $state('');
  let newBackendCommand = $state('');
  let backendsBusy = $state(false);
  let backendsError = $state<string | null>(null);

  const backends = $derived(profile.backends ?? []);

  async function persistBackends(next: BackendDecl[]): Promise<boolean> {
    backendsBusy = true;
    backendsError = null;
    try {
      onUpdated(await saveBackends(profile, next));
      return true;
    } catch (err) {
      backendsError = err instanceof Error ? err.message : String(err);
      return false;
    } finally {
      backendsBusy = false;
    }
  }

  async function addBackend() {
    const name = newBackendName.trim();
    // shortcut: whitespace split only — no quoted args; add a real argv split
    // if a backend command ever needs arguments containing spaces.
    const command = newBackendCommand.trim().split(/\s+/).filter(Boolean);
    if (!name || command.length === 0) {
      backendsError = 'Name and command are required.';
      return;
    }
    if (await persistBackends([...backends, { name, command }])) {
      newBackendName = '';
      newBackendCommand = '';
    }
  }

  function removeBackend(index: number) {
    void persistBackends(backends.filter((_, i) => i !== index));
  }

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

  /** Profiles already broken by earlier edits: prevention only guards new changes. */
  const brokenReasons = $derived.by(() => {
    const reasons: string[] = [];
    const caps = profile.sandbox.capabilities;
    for (const req of requiredCapabilities(profile)) {
      if (caps?.[req.key] !== true) reasons.push(req.reason);
    }
    // filesystem.disabled turns off all deny rules, so they cannot break the app.
    const fsOff = profile.sandbox.filesystem.disabled === true;
    if (!fsOff && profile.sandbox.filesystem.denyRead.some((e) => ownFileConflict(profile, 'denyRead', e))) {
      reasons.push("A hidden path covers this app's own files.");
    }
    if (!fsOff && profile.sandbox.filesystem.denyWrite.some((e) => ownFileConflict(profile, 'denyWrite', e))) {
      reasons.push("A blocked path covers this app's own files.");
    }
    return reasons;
  });

  async function applyPreset(preset: PresetDefinition, restart = isRunning) {
    applying = true;
    applyError = null;
    try {
      const updated = restart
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
    if (isBuiltinActive(preset.id)) return;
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
      // Identity dirs (ownDataDirs) belong to this profile, not the shared
      // preset: strip them from allowWrite before saving.
      const own = new Set(ownDirsOf(profile));
      const input: SaveCustomPresetInput = {
        id: basedOn?.id ?? null,
        name,
        scope: saveScope,
        categoryId: saveScope === 'category' ? profile.category : null,
        config: {
          ...profile.sandbox,
          filesystem: {
            ...profile.sandbox.filesystem,
            allowWrite: profile.sandbox.filesystem.allowWrite.filter((e) =>
              !own.has(typeof e === 'string' ? e : e.path),
            ),
          },
        },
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

  async function applyCustom(preset: CustomPreset, restart = isRunning) {
    applying = true;
    applyError = null;
    try {
      const updated = restart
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
    if (isCustomActive(preset.id)) return;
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
  {#if brokenReasons.length > 0}
    <div
      class="rounded-lg border border-destructive/30 bg-destructive/10 p-3 text-xs text-destructive flex items-start gap-2"
    >
      <AlertTriangle class="size-4 shrink-0 mt-0.5" />
      <div>
        <p class="font-medium">This app can't run as configured</p>
        <ul class="opacity-90 mt-0.5 space-y-0.5 list-disc pl-4">
          {#each brokenReasons as reason (reason)}
            <li>{reason}</li>
          {/each}
        </ul>
      </div>
    </div>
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

  <!-- Backends -->
  <Card class="p-4 space-y-3">
    <div>
      <h3 class="text-sm font-semibold">Backends</h3>
      <p class="text-xs text-muted-foreground">
        Launched inside this sandbox when the app starts, in declaration order.
      </p>
    </div>
    {#if backends.length > 0}
      <div class="space-y-1.5">
        {#each backends as backend, i (backend)}
          <div class="flex items-center justify-between gap-2 rounded-md border border-border bg-muted/40 px-3 py-2">
            <div class="min-w-0">
              <p class="text-xs font-medium truncate">{backend.name}</p>
              <p class="text-xs font-mono text-muted-foreground truncate">
                {backend.command.join(' ')}
              </p>
            </div>
            <Button
              variant="ghost"
              size="sm"
              disabled={backendsBusy}
              onclick={() => removeBackend(i)}
            >
              Remove
            </Button>
          </div>
        {/each}
      </div>
    {/if}
    <div class="flex flex-col sm:flex-row gap-2">
      <Input bind:value={newBackendName} placeholder="Name" class="sm:w-44 shrink-0" />
      <Input
        bind:value={newBackendCommand}
        placeholder="Command, e.g. browse serve"
        class="flex-1"
      />
      <Button onclick={addBackend} disabled={backendsBusy}>
        {backendsBusy ? 'Saving…' : 'Add'}
      </Button>
    </div>
    {#if backendsError}
      <p class="text-xs text-destructive">{backendsError}</p>
    {/if}
  </Card>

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
          {@const isPrimary = selectedPresetId === preset.id}
          <button
            type="button"
            disabled={applying}
            onclick={() => handlePresetClick(preset)}
            class="w-full text-left rounded-lg border p-3 space-y-1 transition-colors cursor-pointer disabled:opacity-60 {isPrimary
              ? 'border-primary bg-primary/10'
              : 'border-border bg-background/50 hover:bg-accent/50'}"
          >
            <div class="flex items-center justify-between gap-2">
              <div class="flex items-center gap-2">
                <span class="text-xs font-semibold">{preset.label}</span>
                {#if preset.recommended}
                  <Badge variant="success">Recommended</Badge>
                {/if}
                {#if isPrimary}
                  {#if isBuiltinActive(preset.id)}
                    <Badge variant="default">
                      <Check class="size-3" />
                      Active
                    </Badge>
                  {:else if selectedChanges.length > 0}
                    <ModifiedPill
                      count={selectedChanges.length}
                      title="This preset is selected, but the profile differs from it"
                    />
                  {/if}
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
  {#if selectedChanges.length > 0}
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
      <div class="space-y-2.5">
        {#each AREA_ORDER as area (area)}
          {@const rows = selectedChanges.filter((c) => c.area === area)}
          {#if rows.length > 0}
            <div class="space-y-1">
              <p class="text-[11px] font-medium uppercase tracking-wide text-muted-foreground">
                {AREA_LABELS[area]}
              </p>
              <div class="divide-y divide-border rounded-md border border-border bg-muted/60">
                {#each rows as row (row.label)}
                  {#if row.detail.length > 1 || row.detail[0]?.startsWith('+') || row.detail[0]?.startsWith('−')}
                    <p class="px-3 py-1.5 text-xs font-medium">{row.label}</p>
                    {#each row.detail as line, i (i)}
                      <div class="px-3 py-2 text-xs font-mono truncate" title={line}>{line}</div>
                    {/each}
                  {:else}
                    <div class="flex items-center justify-between gap-2 px-3 py-2">
                      <span class="text-xs font-medium">{row.label}</span>
                      <span class="font-mono text-[11px] text-muted-foreground">
                        {row.detail[0]}
                      </span>
                    </div>
                  {/if}
                {/each}
              </div>
            </div>
          {/if}
        {/each}
      </div>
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
            {@const isActive = isCustomActive(preset.id)}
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
