<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import {
    Activity,
    Palette,
    Plus,
    RefreshCw,
    Search,
    Settings2,
    ShieldCheck,
    SlidersHorizontal,
  } from '@lucide/svelte';
  import Badge from '$lib/components/ui/badge/Badge.svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Input from '$lib/components/ui/input/Input.svelte';
  import HostDiagnosticsCard from '$lib/components/HostDiagnosticsCard.svelte';
  import AddAppWizard from '$lib/components/wizard/AddAppWizard.svelte';
  import OverviewTab from '$lib/components/tabs/OverviewTab.svelte';
  import PermissionsTab from '$lib/components/tabs/PermissionsTab.svelte';
  import PromptsTab from '$lib/components/tabs/PromptsTab.svelte';
  import ActivityTab from '$lib/components/tabs/ActivityTab.svelte';
  import LaunchTab from '$lib/components/tabs/LaunchTab.svelte';
  import { profilesApi } from '$lib/api/profiles';
  import { themeStore } from '$lib/theme.svelte';
  import type { AppProfile, CategoryDefinition } from '$lib/types/profile';
  import type { CheckEnvResult, ThemeMode } from '$lib/types/sandbox';

  type MainView = 'app' | 'wizard' | 'diagnostics';
  type AppTab = 'overview' | 'permissions' | 'prompts' | 'activity' | 'launch';

  let categories = $state<CategoryDefinition[]>([]);
  let profiles = $state<AppProfile[]>([]);
  let loadingProfiles = $state(true);
  let loadError = $state<string | null>(null);

  let selectedId = $state<string | null>(null);
  let mainView = $state<MainView>('app');
  let activeTab = $state<AppTab>('overview');
  let sidebarSearch = $state('');
  let searchInputRef = $state<HTMLInputElement | null>(null);

  let envResult = $state<CheckEnvResult | null>(null);
  let envError = $state<string | null>(null);
  let envLoading = $state(false);

  const themeOptions: Array<{ value: ThemeMode; label: string }> = [
    { value: 'system-full', label: 'System (Full)' },
    { value: 'system-accent', label: 'System (Accent)' },
    { value: 'light', label: 'Light' },
    { value: 'dark', label: 'Dark' },
  ];

  const filteredProfiles = $derived.by(() => {
    const q = sidebarSearch.trim().toLowerCase();
    if (!q) return profiles;
    return profiles.filter(
      (p) =>
        p.name.toLowerCase().includes(q) ||
        p.target.command.toLowerCase().includes(q) ||
        p.category.toLowerCase().includes(q),
    );
  });

  const selectedProfile = $derived(
    profiles.find((p) => p.id === selectedId) ?? null,
  );

  const selectedCategoryDef = $derived(
    selectedProfile ? categories.find((c) => c.id === selectedProfile.category) : undefined,
  );

  const selectedPresetLabel = $derived.by(() => {
    if (!selectedProfile || !selectedCategoryDef) return selectedProfile?.presetId ?? '';
    return (
      selectedCategoryDef.presets.find((p) => p.id === selectedProfile.presetId)?.label ??
      selectedProfile.presetId
    );
  });

  const isLinux = $derived(
    (envResult?.hostEnvironment.platform ?? 'linux') === 'linux',
  );

  const envHasIssues = $derived(
    Boolean(envError) ||
      (envResult?.dependencies.errors.length ?? 0) > 0 ||
      (envResult?.dependencies.warnings.length ?? 0) > 0 ||
      Boolean(envResult?.hostEnvironment.linux?.usernsRestricted),
  );

  async function runCheckEnv() {
    envLoading = true;
    envError = null;
    try {
      envResult = await invoke<CheckEnvResult>('check_env');
    } catch (err) {
      envError = err instanceof Error ? err.message : String(err);
      envResult = null;
    } finally {
      envLoading = false;
    }
  }

  async function loadInitialData() {
    loadingProfiles = true;
    loadError = null;
    try {
      const [cats, list] = await Promise.all([
        profilesApi.listCategories(),
        profilesApi.listProfiles(),
      ]);
      categories = cats;
      profiles = list;
      if (list.length > 0 && !selectedId) {
        selectedId = list[0].id;
      }
    } catch (err) {
      loadError = err instanceof Error ? err.message : String(err);
    } finally {
      loadingProfiles = false;
    }
  }

  function selectProfile(id: string) {
    selectedId = id;
    activeTab = 'overview';
    mainView = 'app';
  }

  function handleProfileCreated(created: AppProfile) {
    profiles = [...profiles, created].sort((a, b) =>
      a.name.toLowerCase().localeCompare(b.name.toLowerCase()),
    );
    selectedId = created.id;
    activeTab = 'overview';
    mainView = 'app';
  }

  function handleProfileUpdated(updated: AppProfile) {
    profiles = profiles
      .map((p) => (p.id === updated.id ? updated : p))
      .sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()));
  }

  function handleProfileDeleted(deletedId: string) {
    const next = profiles.filter((p) => p.id !== deletedId);
    profiles = next;
    selectedId = next[0]?.id ?? null;
    activeTab = 'overview';
    mainView = 'app';
  }

  function handleGlobalKeydown(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') {
      e.preventDefault();
      searchInputRef?.focus();
    }
  }

  onMount(() => {
    void themeStore.init();
    void runCheckEnv();
    void loadInitialData();
  });
</script>

<svelte:window onkeydown={handleGlobalKeydown} />

<div class="h-screen flex bg-background text-foreground overflow-hidden">
  <!-- Left Sidebar (Master) -->
  <aside class="w-64 shrink-0 border-r border-border bg-card/50 flex flex-col">
    <div class="h-12 px-3 border-b border-border flex items-center justify-between gap-2">
      <div class="flex items-center gap-2 min-w-0">
        <div
          class="size-7 rounded-md bg-primary text-primary-foreground flex items-center justify-center shrink-0"
        >
          <ShieldCheck class="size-4" />
        </div>
        <span class="text-sm font-semibold truncate">Sandbox-It</span>
      </div>

      <Button size="sm" onclick={() => (mainView = 'wizard')}>
        <Plus class="size-3.5" />
        Add
      </Button>
    </div>

    <div class="p-2.5 border-b border-border">
      <div class="relative">
        <Search
          class="size-3.5 text-muted-foreground absolute left-2.5 top-1/2 -translate-y-1/2 pointer-events-none"
        />
        <Input
          bind:ref={searchInputRef}
          bind:value={sidebarSearch}
          placeholder="Search apps… (Ctrl+F)"
          class="pl-8"
        />
      </div>
    </div>

    <nav class="flex-1 overflow-auto p-1.5 space-y-0.5" aria-label="Configured applications">
      {#if loadingProfiles}
        <p class="px-2.5 py-2 text-xs text-muted-foreground">Loading applications…</p>
      {:else if filteredProfiles.length === 0}
        <p class="px-2.5 py-2 text-xs text-muted-foreground">
          {profiles.length === 0 ? 'No sandboxed apps yet.' : 'No matching apps.'}
        </p>
      {:else}
        {#each filteredProfiles as item (item.id)}
          {@const active = mainView === 'app' && selectedId === item.id}
          <button
            type="button"
            onclick={() => selectProfile(item.id)}
            class="w-full text-left rounded-md px-2.5 py-2 transition-colors cursor-pointer {active
              ? 'bg-primary/12 text-foreground'
              : 'hover:bg-accent/60 text-foreground'}"
          >
            <div class="flex items-center justify-between gap-2">
              <span class="text-xs font-medium truncate">{item.name}</span>
              {#if item.customized}
                <span class="size-1.5 rounded-full bg-primary shrink-0" title="Customized"></span>
              {/if}
            </div>
            <p class="text-[11px] text-muted-foreground truncate">
              {categories.find((c) => c.id === item.category)?.label ?? item.category}
            </p>
          </button>
        {/each}
      {/if}
    </nav>

    <div class="p-2 border-t border-border">
      <button
        type="button"
        onclick={() => (mainView = 'diagnostics')}
        class="w-full flex items-center justify-between gap-2 rounded-md px-2.5 py-2 text-xs font-medium transition-colors cursor-pointer {mainView ===
        'diagnostics'
          ? 'bg-primary/12 text-foreground'
          : 'text-muted-foreground hover:bg-accent/60 hover:text-foreground'}"
      >
        <span class="inline-flex items-center gap-2">
          <SlidersHorizontal class="size-3.5" />
          System & Diagnostics
        </span>
        {#if envHasIssues}
          <span class="size-2 rounded-full bg-amber-500" title="Environment notes"></span>
        {/if}
      </button>
    </div>
  </aside>

  <!-- Right Main Pane (Detail) -->
  <main class="flex-1 flex flex-col min-w-0 overflow-hidden">
    {#if mainView === 'wizard'}
      <div class="flex-1 overflow-auto p-6">
        <AddAppWizard
          {categories}
          onCreated={handleProfileCreated}
          onCancel={() => (mainView = 'app')}
        />
      </div>
    {:else if mainView === 'diagnostics'}
      <header
        class="h-12 px-5 border-b border-border bg-card/50 flex items-center justify-between gap-3 shrink-0"
      >
        <h2 class="text-sm font-semibold">System & Diagnostics</h2>
        <div class="flex items-center gap-2">
          <div class="flex items-center gap-1.5">
            <Palette class="size-3.5 text-muted-foreground" />
            <label class="sr-only" for="theme-mode-select">Theme mode</label>
            <select
              id="theme-mode-select"
              class="h-8 rounded-md border border-input bg-card px-2 text-xs text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
              value={themeStore.mode}
              onchange={(e) =>
                themeStore.setMode((e.currentTarget as HTMLSelectElement).value as ThemeMode)}
            >
              {#each themeOptions as option}
                <option value={option.value}>{option.label}</option>
              {/each}
            </select>
          </div>
          <Button variant="outline" size="sm" onclick={runCheckEnv} disabled={envLoading}>
            <RefreshCw class="size-3.5 {envLoading ? 'animate-spin' : ''}" />
            Re-check
          </Button>
        </div>
      </header>
      <div class="flex-1 overflow-auto p-5">
        <div class="max-w-4xl mx-auto space-y-4">
          <div class="flex items-center justify-between">
            <p class="text-xs text-muted-foreground">Detected system theme source:</p>
            <Badge variant="outline">{themeStore.sourceLabel}</Badge>
          </div>
          <HostDiagnosticsCard result={envResult} error={envError} loading={envLoading} />
        </div>
      </div>
    {:else if loadError}
      <div class="flex-1 flex items-center justify-center p-6">
        <div class="max-w-md text-center space-y-2">
          <p class="text-sm font-semibold text-destructive">Failed to load applications</p>
          <p class="text-xs text-muted-foreground">{loadError}</p>
          <Button variant="outline" size="sm" onclick={loadInitialData}>Try Again</Button>
        </div>
      </div>
    {:else if !selectedProfile}
      <!-- Empty State -->
      <div class="flex-1 flex items-center justify-center p-6">
        <div class="max-w-md text-center space-y-3">
          <div
            class="size-12 rounded-xl bg-primary/10 text-primary mx-auto flex items-center justify-center"
          >
            <ShieldCheck class="size-6" />
          </div>
          <div class="space-y-1">
            <h2 class="text-base font-semibold">Protect your apps in a few clicks</h2>
            <p class="text-xs text-muted-foreground leading-relaxed">
              Add an installed desktop app or terminal tool to run it safely with only the folders,
              hardware, and websites it needs.
            </p>
          </div>
          <Button onclick={() => (mainView = 'wizard')}>
            <Plus class="size-4" />
            Add Your First Application
          </Button>
        </div>
      </div>
    {:else}
      <!-- Selected Application Header & 5 Orthogonal Tabs -->
      <header class="px-5 pt-4 border-b border-border bg-card/40 shrink-0 space-y-3">
        <div class="flex items-center justify-between gap-3">
          <div class="min-w-0">
            <div class="flex items-center gap-2">
              <h2 class="text-base font-semibold truncate">{selectedProfile.name}</h2>
              <Badge variant="outline">{selectedPresetLabel}</Badge>
              {#if selectedProfile.customized}
                <Badge variant="secondary">Customized</Badge>
              {/if}
            </div>
            <p class="text-[11px] font-mono text-muted-foreground truncate mt-0.5">
              {selectedProfile.target.command}
            </p>
          </div>
        </div>

        <nav class="flex items-center gap-1 -mb-px" aria-label="Application sections">
          {#each [
            { id: 'overview' as const, label: 'Overview' },
            { id: 'permissions' as const, label: 'Permissions' },
            { id: 'prompts' as const, label: 'Prompts' },
            { id: 'activity' as const, label: 'Activity', icon: Activity },
            { id: 'launch' as const, label: 'Launch', icon: Settings2 },
          ] as tab}
            <button
              type="button"
              onclick={() => (activeTab = tab.id)}
              class="inline-flex items-center gap-1.5 px-3 py-2 text-xs font-medium border-b-2 transition-colors cursor-pointer {activeTab ===
              tab.id
                ? 'border-primary text-foreground'
                : 'border-transparent text-muted-foreground hover:text-foreground'}"
            >
              {tab.label}
            </button>
          {/each}
        </nav>
      </header>

      <div class="flex-1 overflow-auto p-5">
        <div class="max-w-3xl mx-auto">
          {#if activeTab === 'overview'}
            <OverviewTab
              profile={selectedProfile}
              category={selectedCategoryDef}
              {isLinux}
              onUpdated={handleProfileUpdated}
              onNavigateTab={(t) => (activeTab = t)}
            />
          {:else if activeTab === 'permissions'}
            <PermissionsTab profile={selectedProfile} onUpdated={handleProfileUpdated} />
          {:else if activeTab === 'prompts'}
            <PromptsTab profile={selectedProfile} {isLinux} onUpdated={handleProfileUpdated} />
          {:else if activeTab === 'activity'}
            <ActivityTab profile={selectedProfile} {isLinux} />
          {:else if activeTab === 'launch'}
            <LaunchTab
              profile={selectedProfile}
              onUpdated={handleProfileUpdated}
              onDeleted={handleProfileDeleted}
            />
          {/if}
        </div>
      </div>
    {/if}
  </main>
</div>
