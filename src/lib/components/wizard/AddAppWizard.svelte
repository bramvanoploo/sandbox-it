<script lang="ts">
  import { onMount } from 'svelte';
  import {
    AppWindow,
    ArrowLeft,
    ArrowRight,
    Check,
    ChevronDown,
    ChevronRight,
    FolderOpen,
    Search,
    ShieldCheck,
    Terminal,
  } from '@lucide/svelte';
  import Badge from '$lib/components/ui/badge/Badge.svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import Input from '$lib/components/ui/input/Input.svelte';
  import Switch from '$lib/components/ui/switch/Switch.svelte';
  import CommandAutocompleteInput from '$lib/components/CommandAutocompleteInput.svelte';
  import ParametersEditor from '$lib/components/ParametersEditor.svelte';
  import AppIcon from '$lib/components/AppIcon.svelte';
  import InferenceServersCard from '$lib/components/InferenceServersCard.svelte';
  import { LOCKED_INFERENCE_APP_IDS } from '$lib/inference';
  import { discoveryApi, type DiscoveryProgress } from '$lib/api/discovery';
  import { customPresetsApi } from '$lib/api/custom-presets';
  import { profilesApi } from '$lib/api/profiles';
  import { catalogApi } from '$lib/api/catalog';
  import { suggestCategoryForApp } from '$lib/category-detection';
  import { buildCatalogLookupQuery, commandBasename, presetSummaryFor } from '$lib/catalog';
  import type { CatalogLookupQuery, ResolvedCatalogApp } from '$lib/types/catalog';
  import type { DiscoveredApp } from '$lib/types/discovery';
  import type {
    AppCategory,
    AppProfile,
    AppType,
    CategoryDefinition,
    CommandParameter,
    CustomPreset,
    InferenceServerEntry,
  } from '$lib/types/profile';

  interface Props {
    categories: CategoryDefinition[];
    isMacOS?: boolean;
    onCreated: (profile: AppProfile) => void;
    onCancel: () => void;
  }

  let { categories, isMacOS = false, onCreated, onCancel }: Props = $props();

  type StepNum = 1 | 2 | 3 | 4;
  let step = $state<StepNum>(1);
  let mode = $state<'desktop' | 'terminal'>('desktop');

  let installedApps = $state<DiscoveredApp[]>([]);
  let loadingApps = $state(true);
  let scanProgress = $state<DiscoveryProgress | null>(null);
  let appSearch = $state('');
  let selectedDesktopId = $state<string | null>(null);

  let appName = $state('');
  let command = $state('');
  let appType = $state<AppType>('gui');
  let icon = $state<string | null>(null);
  let parameters = $state<CommandParameter[]>([]);
  let workingDir = $state('');
  let useHostAppData = $state(false);
  let showLaunchExtras = $state(false);

  let selectedCategory = $state<AppCategory | null>(null);
  let suggestedCategory = $state<AppCategory | null>(null);
  let selectedPresetId = $state<string>('');
  let customPresets = $state<CustomPreset[]>([]);
  let customPresetId = $state<string | null>(null);
  let inferenceEntries = $state<InferenceServerEntry[]>([]);

  let catalogHit = $state<ResolvedCatalogApp | null>(null);
  let showCategoryPicker = $state(false);
  let lookupSeq = 0;

  let submitting = $state(false);
  let submitError = $state<string | null>(null);
  // Set instead of closing when the backend added the app's own folders.
  let createdProfile = $state<AppProfile | null>(null);

  const filteredApps = $derived.by(() => {
    const q = appSearch.trim().toLowerCase();
    if (!q) return installedApps;
    return installedApps.filter(
      (app) =>
        app.name.toLowerCase().includes(q) ||
        app.command.toLowerCase().includes(q) ||
        (app.comment?.toLowerCase().includes(q) ?? false),
    );
  });

  const sandboxableApps = $derived(filteredApps.filter((app) => !app.macosLaunchBlocked));
  const blockedApps = $derived(filteredApps.filter((app) => app.macosLaunchBlocked));

  function rowClass(app: DiscoveredApp) {
    if (app.macosLaunchBlocked) return 'cursor-not-allowed';
    return selectedDesktopId === app.id
      ? 'bg-primary/10 cursor-pointer'
      : 'hover:bg-accent/50 cursor-pointer';
  }

  const activeCategoryDef = $derived(
    selectedCategory ? categories.find((c) => c.id === selectedCategory) ?? null : null,
  );

  const applicableCustomPresets = $derived(
    customPresets.filter(
      (p) => p.scope === 'global' || (p.scope === 'category' && p.categoryId === selectedCategory),
    ),
  );

  // Built-in and custom presets are mutually exclusive choices. The built-in id stays
  // stored alongside a custom pick so the built-in baseline stays resolvable.
  function chooseBuiltInPreset(presetId: string) {
    selectedPresetId = presetId;
    customPresetId = null;
  }

  function chooseCustomPreset(presetId: string) {
    customPresetId = presetId;
  }

  // Catalog hit → Application → Protection; miss adds a Category step. ai-agent appends a
  // trailing Inference step so the Protection step stays uncluttered.
  const protectionStep = $derived(catalogHit && !showCategoryPicker ? 2 : 3);
  // Vendor-locked agents can't use custom servers — no Inference step for them.
  const lockedApp = $derived(catalogHit !== null && LOCKED_INFERENCE_APP_IDS.has(catalogHit.id));
  const stepItems = $derived.by((): { num: StepNum; label: string }[] => {
    const items: { num: StepNum; label: string }[] =
      catalogHit && !showCategoryPicker
        ? [
            { num: 1, label: '1. Application' },
            { num: 2, label: '2. Protection' },
          ]
        : [
            { num: 1, label: '1. Application' },
            { num: 2, label: '2. Category' },
            { num: 3, label: '3. Protection' },
          ];
    if (selectedCategory === 'ai-agent' && !lockedApp) {
      items.push({
        num: (protectionStep + 1) as StepNum,
        label: `${protectionStep + 1}. Inference`,
      });
    }
    return items;
  });

  const step1Valid = $derived(appName.trim().length > 0 && command.trim().length > 0);
  const step2Valid = $derived(selectedCategory !== null);
  let nameEdited = $state(false);

  async function selectInstalledApp(app: DiscoveredApp) {
    if (app.macosLaunchBlocked) return;
    selectedDesktopId = app.id;
    appName = app.name;
    command = app.command;
    icon = app.icon ?? null;
    appType = app.terminal ? 'tui' : 'gui';
    parameters = app.args.map((arg) => ({ flag: arg, value: null }));
    catalogHit = null;
    showCategoryPicker = false;

    const seq = ++lookupSeq;
    const hit = await lookupByQuery(buildCatalogLookupQuery(app));
    if (seq !== lookupSeq) return;
    if (hit) {
      applyCatalogHit(hit);
      return;
    }

    const guess = suggestCategoryForApp(app);
    suggestedCategory = guess;
    if (guess) {
      chooseCategory(guess);
    } else {
      selectedCategory = null;
      selectedPresetId = '';
      customPresetId = null;
    }
  }

  async function lookupByQuery(query: CatalogLookupQuery): Promise<ResolvedCatalogApp | null> {
    try {
      return await catalogApi.lookup(query);
    } catch {
      return null;
    }
  }

  function applyCatalogHit(hit: ResolvedCatalogApp) {
    catalogHit = hit;
    suggestedCategory = hit.category;
    chooseCategory(hit.category);
    appType = hit.appType;
    if (hit.defaults.workingDir) {
      workingDir = hit.defaults.workingDir;
    }
  }

  async function lookupExecutable(command: string) {
    const binary = commandBasename(command);
    if (!binary) return;
    catalogHit = null;
    showCategoryPicker = false;
    const seq = ++lookupSeq;
    const hit = await lookupByQuery({ binary });
    if (seq !== lookupSeq) return;
    if (hit) {
      applyCatalogHit(hit);
    } else {
      // A miss must not keep a previous app's category/preset selected.
      selectedCategory = null;
      selectedPresetId = '';
      customPresetId = null;
      suggestedCategory = null;
    }
  }

  async function browseExecutable() {
    const picked = await discoveryApi.pickExecutableFile();
    if (!picked) return;
    selectedDesktopId = null;
    suggestedCategory = null;
    command = picked;
    if (!appName.trim()) {
      appName = commandBasename(picked);
    }
    if (mode === 'desktop') {
      appType = 'gui';
    }
    await lookupExecutable(picked);
  }

  async function browseWorkingFolder() {
    const picked = await discoveryApi.pickFolder('Select app working folder');
    if (picked) {
      workingDir = picked;
    }
  }

  function chooseMode(nextMode: 'desktop' | 'terminal') {
    mode = nextMode;
    suggestedCategory = null;
    if (nextMode === 'terminal' && appType === 'gui') {
      appType = 'tui';
    } else if (nextMode === 'desktop') {
      appType = 'gui';
    }
  }

  function chooseCategory(catId: AppCategory) {
    selectedCategory = catId;
    customPresetId = null;
    if (catId !== 'ai-agent') inferenceEntries = [];
    const def = categories.find((c) => c.id === catId);
    if (!def) return;
    const rec = def.presets.find((p) => p.recommended) ?? def.presets[0];
    if (rec) {
      selectedPresetId = rec.id;
    }
    if (!workingDir.trim() && def.defaultFolders.length > 0) {
      workingDir = def.defaultFolders[0];
    }
  }

  function looksLikeChromium(cmd: string): boolean {
    const lower = cmd.toLowerCase();
    return /chrom|brave|electron|vivaldi|edge|opera/.test(lower);
  }

  async function createProfile() {
    if (!step1Valid || !selectedCategory || !activeCategoryDef) return;
    submitting = true;
    submitError = null;
    try {
      const profile = await profilesApi.createFromPreset({
        name: appName.trim(),
        appType,
        category: selectedCategory,
        presetId: selectedPresetId,
        customPresetId,
        icon,
        appId: catalogHit?.id ?? selectedDesktopId ?? null,
        command: command.trim(),
        parameters,
        workingDir: workingDir.trim() || null,
        chromiumProxyHint: catalogHit?.defaults.chromiumProxyHint ?? looksLikeChromium(command),
        extraAllowWrite: catalogHit?.defaults.extraAllowWrite,
        extraAllowedDomains: catalogHit?.defaults.extraAllowedDomains,
        extraCapabilities: catalogHit?.defaults.extraCapabilities ?? undefined,
        ownDataDirs: catalogHit?.defaults.ownDataDirs,
        useHostAppData: !isMacOS || appType !== 'gui' ? useHostAppData : false,
        inferenceServers: inferenceEntries.length ? inferenceEntries : undefined,
      });
      if ((profile.ownDataDirs ?? []).length > 0) {
        createdProfile = profile;
      } else {
        onCreated(profile);
      }
    } catch (err) {
      submitError = err instanceof Error ? err.message : String(err);
    } finally {
      submitting = false;
    }
  }

  function handleWindowKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      onCancel();
    }
  }

  onMount(async () => {
    const unlisten = await discoveryApi.onDiscoveryProgress((progress) => {
      scanProgress = progress;
    });
    try {
      installedApps = await discoveryApi.listInstalledApps();
    } catch {
      installedApps = [];
    } finally {
      loadingApps = false;
      unlisten();
    }
    try {
      customPresets = await customPresetsApi.list();
    } catch {
      customPresets = [];
    }
  });
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<div class="max-w-3xl w-full mx-auto space-y-4">
  <div class="flex items-center justify-between gap-3">
    <div>
      <div class="flex items-center gap-2">
        <h2 class="text-base font-semibold">Add Application</h2>
        {#if appName.trim()}
          <span
            class="inline-flex items-center gap-1.5 rounded-md border border-border bg-muted/60 px-2 py-0.5 text-xs font-medium"
          >
            <AppIcon
              icon={icon}
              category={selectedCategory ?? 'desktop-utility'}
              class="size-3.5 shrink-0"
            />
            {appName.trim()}
          </span>
        {/if}
      </div>
      <p class="text-xs text-muted-foreground">
        Pick your app and how it's used — Sandbox-It configures safe permissions automatically.
      </p>
    </div>
    <Button variant="ghost" size="sm" onclick={onCancel}>Cancel</Button>
  </div>

  <!-- Step Indicator (2 steps on catalog hit, 3 on miss) -->
  <div class="grid gap-2" style="grid-template-columns: repeat({stepItems.length}, minmax(0, 1fr));">
    {#each stepItems as item (item.num)}
      <button
        type="button"
        disabled={(item.num > 1 && !step1Valid) || (item.num >= protectionStep && !step2Valid)}
        onclick={() => {
          if (
            item.num === 1 ||
            (item.num >= 2 && item.num < protectionStep && step1Valid) ||
            (item.num >= protectionStep && step1Valid && step2Valid)
          ) {
            step = item.num;
          }
        }}
        class="flex items-center gap-2 rounded-md border px-3 py-2 text-xs font-medium transition-colors cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed {step ===
        item.num
          ? 'border-primary bg-primary/10 text-foreground'
          : step > item.num
            ? 'border-border bg-card text-foreground'
            : 'border-border bg-card/50 text-muted-foreground'}"
      >
        <span
          class="size-5 rounded-full flex items-center justify-center text-[11px] font-semibold {step >=
          item.num
            ? 'bg-primary text-primary-foreground'
            : 'bg-muted text-muted-foreground'}"
        >
          {#if step > item.num}
            <Check class="size-3" />
          {:else}
            {item.num}
          {/if}
        </span>
        {item.label}
      </button>
    {/each}
  </div>

  {#if createdProfile}
    <Card class="p-4 space-y-4">
      <div class="space-y-1">
        <h3 class="text-sm font-semibold">Sandbox created for {createdProfile.name}</h3>
        <p class="text-xs text-muted-foreground">
          These folders belong to the app, so they are allowed to read and write. They stay allowed
          when you switch presets.
        </p>
      </div>
      <ul class="text-xs font-mono bg-muted/70 rounded px-2 py-1.5 space-y-0.5">
        {#each createdProfile.ownDataDirs ?? [] as dir (dir)}
          <li>{dir}</li>
        {/each}
      </ul>
      <div class="flex justify-end">
        <Button onclick={() => createdProfile && onCreated(createdProfile)}>
          <Check class="size-3.5" />
          Done
        </Button>
      </div>
    </Card>
  {:else if step === 1}
    <Card class="p-4 space-y-4">
      <div class="inline-flex rounded-md border border-border bg-muted/60 p-0.5">
        <button
          type="button"
          onclick={() => chooseMode('desktop')}
          class="inline-flex items-center gap-1.5 rounded px-3 py-1.5 text-xs font-medium transition-colors cursor-pointer {mode ===
          'desktop'
            ? 'bg-card text-foreground shadow-xs'
            : 'text-muted-foreground hover:text-foreground'}"
        >
          <AppWindow class="size-3.5" />
          Desktop Application
        </button>
        <button
          type="button"
          onclick={() => chooseMode('terminal')}
          class="inline-flex items-center gap-1.5 rounded px-3 py-1.5 text-xs font-medium transition-colors cursor-pointer {mode ===
          'terminal'
            ? 'bg-card text-foreground shadow-xs'
            : 'text-muted-foreground hover:text-foreground'}"
        >
          <Terminal class="size-3.5" />
          Terminal / CLI Tool
        </button>
      </div>

      {#if mode === 'desktop'}
        <div class="space-y-2.5">
          <div class="flex items-center gap-2">
            <div class="relative flex-1">
              <Search
                class="size-3.5 text-muted-foreground absolute left-2.5 top-1/2 -translate-y-1/2 pointer-events-none"
              />
              <Input
                placeholder="Filter installed applications…"
                class="pl-8"
                bind:value={appSearch}
              />
            </div>
            <Button variant="outline" size="sm" onclick={browseExecutable}>
              <FolderOpen class="size-3.5" />
              Browse for executable…
            </Button>
          </div>

          <div class="max-h-56 overflow-auto rounded-md border border-border divide-y divide-border bg-muted/60">
            {#if loadingApps}
              <div class="p-3 space-y-2">
                <p class="text-xs text-muted-foreground">Scanning installed applications…</p>
                {#if scanProgress && scanProgress.total > 0}
                  <div
                    class="h-1.5 rounded-full bg-muted overflow-hidden"
                    role="progressbar"
                    aria-valuenow={Math.round((scanProgress.done / scanProgress.total) * 100)}
                    aria-valuemin={0}
                    aria-valuemax={100}
                  >
                    <div
                      class="h-full rounded-full bg-primary transition-[width] duration-150"
                      style="width: {Math.round((scanProgress.done / scanProgress.total) * 100)}%"
                    ></div>
                  </div>
                  <p class="text-[11px] text-muted-foreground tabular-nums">
                    {scanProgress.done} / {scanProgress.total}
                  </p>
                {/if}
              </div>
            {:else if filteredApps.length === 0}
              <p class="p-3 text-xs text-muted-foreground">
                No matching desktop apps found. Use <strong>Browse for executable…</strong> to pick
                any binary or AppImage.
              </p>
            {:else}
              {#snippet appRow(app: DiscoveredApp)}
                <button
                  type="button"
                  onclick={() => selectInstalledApp(app)}
                  aria-disabled={app.macosLaunchBlocked}
                  title={app.macosLaunchNote}
                  class="w-full text-left px-3 py-2 flex items-center justify-between gap-3 transition-colors {rowClass(app)}"
                >
                  <div class="flex items-center gap-2 min-w-0 {app.macosLaunchBlocked ? 'opacity-60' : ''}">
                    <AppIcon
                      icon={app.icon}
                      category={suggestCategoryForApp(app) ?? 'desktop-utility'}
                      class="size-4 shrink-0"
                    />
                    <div class="min-w-0">
                      <p class="text-xs font-medium truncate">{app.name}</p>
                      <p class="text-[11px] text-muted-foreground truncate">
                        {app.comment || app.command}
                      </p>
                    </div>
                  </div>
                  <span class="flex items-center gap-1.5 shrink-0">
                    {#if selectedDesktopId === app.id}
                      <Badge variant="default">Selected</Badge>
                    {/if}
                    {#if app.macosLaunchBlocked}
                      <Badge variant="outline" class="shrink-0 whitespace-nowrap">Can't sandbox</Badge>
                    {:else if app.macosLaunchNote}
                      <Badge variant="outline" class="shrink-0 whitespace-nowrap">Launch constraints</Badge>
                    {/if}
                  </span>
                  {#if app.macosLaunchNote}
                    <span class="sr-only">{app.macosLaunchNote}</span>
                  {/if}
                </button>
              {/snippet}
              {#if blockedApps.length && sandboxableApps.length}
                <p class="px-3 py-1 text-[11px] font-medium text-muted-foreground">Sandboxable</p>
              {/if}
              {#each sandboxableApps as app (app.desktopFile)}
                {@render appRow(app)}
              {/each}
              {#if blockedApps.length}
                <p class="px-3 py-1 text-[11px] font-medium text-muted-foreground">Can't be sandboxed</p>
                {#each blockedApps as app (app.desktopFile)}
                  {@render appRow(app)}
                {/each}
              {/if}
            {/if}
          </div>

          {#if command}
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-2.5 pt-1">
              <div class="space-y-1">
                <label for="wizard-desktop-name" class="text-xs font-medium">Display Name</label>
                <Input id="wizard-desktop-name" bind:value={appName} placeholder="Application name" />
              </div>
              <div class="space-y-1">
                <label for="wizard-desktop-cmd" class="text-xs font-medium">Executable</label>
                <Input id="wizard-desktop-cmd" bind:value={command} class="font-mono" />
              </div>
            </div>
          {/if}
        </div>
      {:else}
        <div class="space-y-3">
          <div class="space-y-1">
            <label for="wizard-cli-cmd" class="text-xs font-medium">Command or Binary / Script</label>
            <CommandAutocompleteInput
              bind:value={command}
              placeholder="Type a command (Tab autocompletes) or browse…"
              onchange={async (next) => {
                if (!nameEdited && next.trim() && !next.endsWith('/')) {
                  appName = commandBasename(next);
                }
                await lookupExecutable(next);
              }}
              onBrowse={browseExecutable}
            />
          </div>

          <div class="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
            <div class="space-y-1">
              <label for="wizard-cli-name" class="text-xs font-medium">Display Name</label>
              <Input
                id="wizard-cli-name"
                bind:value={appName}
                oninput={() => (nameEdited = true)}
                placeholder="e.g. OpenCode"
              />
            </div>

            <div class="space-y-1">
              <span class="text-xs font-medium block">Terminal Behavior</span>
              <div class="inline-flex rounded-md border border-border bg-muted/60 p-0.5">
                <button
                  type="button"
                  onclick={() => (appType = 'tui')}
                  class="rounded px-2.5 py-1 text-xs font-medium cursor-pointer {appType === 'tui'
                    ? 'bg-card text-foreground shadow-xs'
                    : 'text-muted-foreground'}"
                >
                  Interactive (TUI)
                </button>
                <button
                  type="button"
                  onclick={() => (appType = 'cli')}
                  class="rounded px-2.5 py-1 text-xs font-medium cursor-pointer {appType === 'cli'
                    ? 'bg-card text-foreground shadow-xs'
                    : 'text-muted-foreground'}"
                >
                  Command / Service (CLI)
                </button>
              </div>
            </div>
          </div>
        </div>
      {/if}

      <div class="border-t border-border pt-3 space-y-2">
        <button
          type="button"
          class="inline-flex items-center gap-1 text-xs font-medium text-muted-foreground hover:text-foreground cursor-pointer"
          onclick={() => (showLaunchExtras = !showLaunchExtras)}
        >
          {#if showLaunchExtras}
            <ChevronDown class="size-3.5" />
          {:else}
            <ChevronRight class="size-3.5" />
          {/if}
          Launch parameters & working folder (optional)
        </button>

        {#if showLaunchExtras}
          <div class="space-y-3 pt-1">
            <div class="space-y-1">
              <span class="text-xs font-medium block">Parameters</span>
              <ParametersEditor bind:parameters />
            </div>
            <div class="space-y-1">
              <label for="wizard-workdir" class="text-xs font-medium">Working Folder</label>
              <div class="flex items-center gap-1.5">
                <Input
                  id="wizard-workdir"
                  bind:value={workingDir}
                  placeholder="~/Projects"
                  class="font-mono"
                />
                <Button variant="outline" size="sm" onclick={browseWorkingFolder}>
                  <FolderOpen class="size-3.5" />
                  Browse…
                </Button>
              </div>
            </div>
            {#if !isMacOS || appType !== 'gui'}
              <div class="flex items-center justify-between gap-4 rounded-md border border-border bg-muted/60 px-3 py-2.5">
                <div class="min-w-0">
                  <p class="text-xs font-medium">Use the app's host data folders</p>
                  <p class="text-[11px] text-muted-foreground">
                    Skip the sandboxed config redirect so the app keeps using its real host data folders.
                  </p>
                </div>
                <Switch
                  aria-label="Use host app data"
                  checked={useHostAppData}
                  onchange={(next) => (useHostAppData = next)}
                />
              </div>
            {/if}
          </div>
        {/if}
      </div>

      <div class="flex justify-end">
        <Button onclick={() => (step = 2)} disabled={!step1Valid}>
          {catalogHit && !showCategoryPicker ? 'Next: Protection' : 'Next: Category'}
          <ArrowRight class="size-3.5" />
        </Button>
      </div>
    </Card>
  {:else if step === 2 && (showCategoryPicker || !catalogHit)}
    <Card class="p-4 space-y-4">
      <div>
        <h3 class="text-sm font-semibold">What kind of app is {appName || 'this'}?</h3>
        <p class="text-xs text-muted-foreground">
          This ensures the hardware it genuinely needs (like speakers, mic, or terminal) stays
          working.
        </p>
      </div>

      <div class="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
        {#each categories as cat (cat.id)}
          <button
            type="button"
            onclick={() => chooseCategory(cat.id)}
            class="text-left rounded-lg border p-3 space-y-1 transition-colors cursor-pointer {selectedCategory ===
            cat.id
              ? 'border-primary bg-primary/10'
              : 'border-border bg-card hover:bg-accent/50'}"
          >
            <div class="flex items-center justify-between gap-2">
              <span class="text-xs font-semibold">{cat.label}</span>
              <div class="flex items-center gap-1 shrink-0">
                {#if suggestedCategory === cat.id}
                  <Badge variant="success">Suggested</Badge>
                {/if}
                {#if selectedCategory === cat.id}
                  <Badge variant="default">Selected</Badge>
                {/if}
              </div>
            </div>
            <p class="text-[11px] text-muted-foreground leading-relaxed">{cat.description}</p>
          </button>
        {/each}
      </div>

      {#if selectedCategory === 'system-utility'}
        <p class="text-[11px] text-muted-foreground rounded-md border border-border bg-muted/50 px-3 py-2">
          Note: Low-level disk or hardware administration tools (such as Disks or GParted) talk to
          privileged host services and may be limited to read-only inspection inside a strict
          sandbox.
        </p>
      {:else if !selectedCategory}
        <p class="text-[11px] text-muted-foreground">
          Select the category that best describes what this application does to continue.
        </p>
      {/if}

      <div class="flex items-center justify-between">
        <Button variant="outline" size="sm" onclick={() => (step = 1)}>
          <ArrowLeft class="size-3.5" />
          Back
        </Button>
        <Button
          onclick={() => {
            showCategoryPicker = false;
            step = protectionStep;
          }}
          disabled={!step2Valid}
        >
          Next: Protection Level
          <ArrowRight class="size-3.5" />
        </Button>
      </div>
    </Card>
  {:else if step === protectionStep && activeCategoryDef}
    <Card class="p-4 space-y-4">
      <div>
        <h3 class="text-sm font-semibold">Choose a protection level</h3>
        <p class="text-xs text-muted-foreground">
          Tailored for <strong>{activeCategoryDef.label}</strong>. You can adjust any detail later.
        </p>
      </div>

      {#if catalogHit}
        <div
          class="rounded-md border border-primary/30 bg-primary/5 px-3 py-2 text-xs flex items-center gap-2 flex-wrap"
        >
          <span>
            Recognized as <strong>{catalogHit.name}</strong> ({activeCategoryDef.label})
          </span>
          <button
            type="button"
            class="underline cursor-pointer text-muted-foreground hover:text-foreground"
            onclick={() => {
              // Override = reject recognition: drop deltas, banner and preset overrides,
              // and fall back to the full 3-step flow.
              catalogHit = null;
              showCategoryPicker = true;
              step = 2;
            }}
          >
            Change category
          </button>
        </div>
      {/if}

      <div class="space-y-1">
        <label for="wizard-step3-folder" class="text-xs font-medium">
          {activeCategoryDef.folderPromptLabel}
        </label>
        <div class="flex items-center gap-1.5">
          <Input
            id="wizard-step3-folder"
            bind:value={workingDir}
            placeholder={activeCategoryDef.defaultFolders[0] ?? '~/Projects'}
            class="font-mono"
          />
          <Button variant="outline" size="sm" onclick={browseWorkingFolder}>
            <FolderOpen class="size-3.5" />
            Browse…
          </Button>
        </div>
      </div>

      <div class="space-y-2">
        {#each activeCategoryDef.presets as preset (preset.id)}
          <button
            type="button"
            onclick={() => chooseBuiltInPreset(preset.id)}
            class="w-full text-left rounded-lg border p-3 space-y-1 transition-colors cursor-pointer {!customPresetId &&
            selectedPresetId === preset.id
              ? 'border-primary bg-primary/10'
              : 'border-border bg-card hover:bg-accent/50'}"
          >
            <div class="flex items-center justify-between gap-2">
              <div class="flex items-center gap-2">
                <span class="text-xs font-semibold">{preset.label}</span>
                {#if preset.recommended}
                  <Badge variant="success">Recommended</Badge>
                {/if}
              </div>
              <Badge variant="outline" class="capitalize">{preset.protectionLevel}</Badge>
            </div>
            <p class="text-xs text-muted-foreground">{presetSummaryFor(preset, catalogHit)}</p>
          </button>
        {/each}
      </div>

      {#if applicableCustomPresets.length > 0}
        <div class="space-y-2 border-t border-border pt-3">
          <p class="text-xs font-medium text-muted-foreground">Custom presets</p>
          {#each applicableCustomPresets as preset (preset.id)}
            <button
              type="button"
              onclick={() => chooseCustomPreset(preset.id)}
              class="w-full text-left rounded-lg border p-3 transition-colors cursor-pointer {customPresetId ===
              preset.id
                ? 'border-primary bg-primary/10'
                : 'border-border bg-card hover:bg-accent/50'}"
            >
              <div class="flex items-center justify-between gap-2">
                <span class="text-xs font-semibold">{preset.name}</span>
                <Badge variant="outline" class="capitalize">
                  {preset.scope === 'global' ? 'Global' : 'Category'}
                </Badge>
              </div>
            </button>
          {/each}
        </div>
      {/if}

      {#if submitError}
        <div
          class="rounded-md border border-destructive/30 bg-destructive/10 p-2.5 text-xs text-destructive"
        >
          {submitError}
        </div>
      {/if}

      <div class="flex items-center justify-between">
        <Button
          variant="outline"
          size="sm"
          onclick={() => (step = catalogHit && !showCategoryPicker ? 1 : 2)}
          disabled={submitting}
        >
          <ArrowLeft class="size-3.5" />
          Back
        </Button>
        {#if selectedCategory === 'ai-agent' && !lockedApp}
          <Button onclick={() => (step = protectionStep + 1)}>
            Next: Inference
            <ArrowRight class="size-3.5" />
          </Button>
        {:else}
          <Button onclick={createProfile} disabled={submitting}>
            <ShieldCheck class="size-3.5" />
            {submitting ? 'Creating…' : 'Create Sandbox Profile'}
          </Button>
        {/if}
      </div>
    </Card>
  {:else if selectedCategory === 'ai-agent'}
    <Card class="p-4 space-y-4">
      <p class="text-xs text-muted-foreground">
        Which model servers may this app talk to? Add one or more, or skip to create without any.
      </p>
      <InferenceServersCard
        entries={inferenceEntries}
        onChange={(next) => (inferenceEntries = next)}
      />
      {#if submitError}
        <div
          class="rounded-md border border-destructive/30 bg-destructive/10 p-2.5 text-xs text-destructive"
        >
          {submitError}
        </div>
      {/if}
      <div class="flex items-center justify-between">
        <Button variant="outline" size="sm" onclick={() => (step = protectionStep)}>
          <ArrowLeft class="size-3.5" />
          Back
        </Button>
        <Button onclick={createProfile} disabled={submitting}>
          <ShieldCheck class="size-3.5" />
          {submitting ? 'Creating…' : 'Create Sandbox Profile'}
        </Button>
      </div>
    </Card>
  {/if}
</div>
