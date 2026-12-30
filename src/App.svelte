<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import { invoke, isTauri } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import {
    ChevronLeft,
    ChevronRight,
    Info,
    Play,
    Plus,
    RefreshCw,
    Search,
    Settings,
    ShieldAlert,
    ShieldCheck,
    SlidersHorizontal,
    Square,
  } from '@lucide/svelte';
  import Badge from '$lib/components/ui/badge/Badge.svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Input from '$lib/components/ui/input/Input.svelte';
  import Switch from '$lib/components/ui/switch/Switch.svelte';
  import HostDiagnosticsCard from '$lib/components/HostDiagnosticsCard.svelte';
  import SettingsPage from '$lib/components/SettingsPage.svelte';
  import UpdateBanner from '$lib/components/UpdateBanner.svelte';
  import ReleaseNotesOverlay from '$lib/components/ReleaseNotesOverlay.svelte';
  import AboutPage from '$lib/components/AboutPage.svelte';
  import LaunchConflictModal from '$lib/components/LaunchConflictModal.svelte';
  import OwnDirAllowedModal from '$lib/components/OwnDirAllowedModal.svelte';
  import AddAppWizard from '$lib/components/wizard/AddAppWizard.svelte';
  import AppIcon from '$lib/components/AppIcon.svelte';
  import BrandLogo from '$lib/components/BrandLogo.svelte';
  import WaveGridBackground from '$lib/components/WaveGridBackground.svelte';
  import { dismissAppSplash } from '$lib/brand-splash';
  import OverviewTab from '$lib/components/tabs/OverviewTab.svelte';
  import FilesTab from '$lib/components/tabs/FilesTab.svelte';
  import NetworkTab from '$lib/components/tabs/NetworkTab.svelte';
  import HardwareTab from '$lib/components/tabs/HardwareTab.svelte';
  import CredentialsTab from '$lib/components/tabs/CredentialsTab.svelte';
  import { saveExpertMode } from '$lib/components/tabs/profile-edit';
  import ActivityTab from '$lib/components/tabs/ActivityTab.svelte';
  import LaunchTab from '$lib/components/tabs/LaunchTab.svelte';
  import { profilesApi } from '$lib/api/profiles';
  import { customPresetsApi } from '$lib/api/custom-presets';
  import { mergeActivityBatch, sessionsApi } from '$lib/api/sessions';
  import { baselineFor } from '$lib/preset-diff';
  import { themeStore } from '$lib/theme.svelte';
  import { settingsStore } from '$lib/settings.svelte';
  import { updatesStore } from '$lib/updates.svelte';
  import type {
    AppProfile,
    CategoryDefinition,
    CustomPreset,
    SandboxRuntimeConfig,
  } from '$lib/types/profile';
  import type { CheckEnvResult } from '$lib/types/sandbox';
  import type {
    ActivityEntry,
    LaunchConflict,
    OwnDirAllowed,
    SessionSummary,
  } from '$lib/types/session';

  type MainView = 'app' | 'wizard' | 'diagnostics' | 'settings' | 'about';
  type AppTab =
    | 'overview'
    | 'files'
    | 'network'
    | 'hardware'
    | 'credentials'
    | 'activity'
    | 'launch';

  const TABS: ReadonlyArray<{ id: AppTab; label: string }> = [
    { id: 'overview', label: 'Overview' },
    { id: 'files', label: 'Files & folders' },
    { id: 'network', label: 'Network' },
    { id: 'hardware', label: 'Hardware & devices' },
    { id: 'credentials', label: 'Credentials' },
    { id: 'activity', label: 'Activity' },
    { id: 'launch', label: 'Launch' },
  ];

  function selectTab(id: AppTab) {
    activeTab = id;
    if (id === 'activity' && selectedProfile) {
      void refreshActivityFor(selectedProfile.id);
    }
  }

  function stepTab(dir: 1 | -1) {
    const next = TABS[TABS.findIndex((tab) => tab.id === activeTab) + dir];
    if (next) selectTab(next.id);
  }

  let tabNav = $state<HTMLElement | null>(null);

  function revealActiveTab() {
    tabNav
      ?.querySelector<HTMLElement>(`[data-tab="${activeTab}"]`)
      ?.scrollIntoView({ inline: 'nearest', block: 'nearest' });
  }

  // Keep the active tab in view when the strip overflows.
  $effect(() => {
    if (tabNav) revealActiveTab();
  });

  // A resize narrows the viewport without moving scrollLeft, so re-reveal.
  $effect(() => {
    if (!tabNav) return;
    window.addEventListener('resize', revealActiveTab);
    return () => window.removeEventListener('resize', revealActiveTab);
  });

  let categories = $state<CategoryDefinition[]>([]);
  let profiles = $state<AppProfile[]>([]);
  let loadingProfiles = $state(true);
  let loadError = $state<string | null>(null);
  let loadWarnings = $state<string[]>([]);

  let splashActive = $state(
    typeof document !== 'undefined' && Boolean(document.getElementById('app-splash')),
  );

  // Keep the pre-mount animated Isometric Vault splash visible until initial
  // profiles/state have loaded so the app never flashes an empty shell.
  $effect(() => {
    if (!loadingProfiles) {
      dismissAppSplash(document, undefined, () => {
        splashActive = false;
      });
    }
  });

  const bgMode = $derived(settingsStore.appSettings.background_animation);

  let sessions = $state<SessionSummary[]>([]);
  let activityByProfile = $state<Record<string, ActivityEntry[]>>({});
  let restartPendingProfiles = new SvelteSet<string>();
  let sessionError = $state<string | null>(null);

  // Drop restart offers once an app stops (it picks up new rules on next launch).
  $effect(() => {
    const activeIds = new Set(sessions.map((s) => s.profileId));
    for (const id of [...restartPendingProfiles]) {
      if (!activeIds.has(id)) restartPendingProfiles.delete(id);
    }
  });
  let launching = $state(false);
  let launchConflicts = $state<LaunchConflict[] | null>(null);
  let ownDirAllowed = $state<OwnDirAllowed | null>(null);

  let selectedId = $state<string | null>(null);
  let customPresets = $state<CustomPreset[]>([]);
  let presetBaselines = $state<Record<string, SandboxRuntimeConfig>>({});
  let mainView = $state<MainView>('app');
  let activeTab = $state<AppTab>('overview');
  let sidebarSearch = $state('');
  let searchInputRef = $state<HTMLInputElement | null>(null);

  let envResult = $state<CheckEnvResult | null>(null);
  let envError = $state<string | null>(null);
  let envLoading = $state(false);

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

  /** Sandbox config the selected profile is based on: custom preset config when set, else the
   * built-in preset baseline (its own sandbox until the baseline commands resolve). */
  const sandboxBaseline = $derived(
    selectedProfile
      ? baselineFor(
          selectedProfile,
          customPresets,
          presetBaselines[selectedProfile.presetId] ?? selectedProfile.sandbox,
        )
      : null,
  );

  const presetBaselineSpec = $derived.by(() => {
    const p = selectedProfile;
    if (!p) return null;
    const presets = categories.find((c) => c.id === p.category)?.presets ?? [];
    const ids = presets.length > 0 ? presets.map((pr) => pr.id) : [p.presetId];
    return {
      key: JSON.stringify([p.category, p.appType, p.target.workingDir ?? null, ids]),
      category: p.category,
      appType: p.appType,
      workingDir: p.target.workingDir ?? undefined,
      ids,
    };
  });

  const presetBaselineKey = $derived(presetBaselineSpec?.key ?? null);

  // Every preset config of the selected profile's category: the Overview tab marks the profile's
  // own preset and detects tweaks that equal another preset exactly.
  $effect(() => {
    if (!presetBaselineKey) {
      presetBaselines = {};
      return;
    }
    const spec = untrack(() => presetBaselineSpec);
    if (!spec) {
      presetBaselines = {};
      return;
    }
    let cancelled = false;
    presetBaselines = {};
    Promise.all(
      spec.ids.map((id) =>
        profilesApi
          .presetBaseline(spec.category, id, spec.appType, spec.workingDir)
          .then((cfg) => [id, cfg] as const)
          .catch(() => null),
      ),
    ).then((pairs) => {
      if (cancelled) return;
      const byId: Record<string, SandboxRuntimeConfig> = {};
      for (const pair of pairs) if (pair) byId[pair[0]] = pair[1];
      presetBaselines = byId;
    });
    return () => {
      cancelled = true;
    };
  });

  const selectedSession = $derived(
    selectedProfile ? sessions.find((s) => s.profileId === selectedProfile.id) ?? null : null,
  );

  const selectedActivity = $derived(
    selectedProfile ? activityByProfile[selectedProfile.id] ?? [] : [],
  );

  const selectedBlockedCount = $derived(
    selectedActivity
      .filter((e) => e.outcome === 'blocked')
      .reduce((acc, e) => acc + e.count, 0),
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

  const isMacOS = $derived(
    envResult?.hostEnvironment.platform === 'macos',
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

  async function refreshActivityFor(profileId: string) {
    try {
      const items = await sessionsApi.listActivity(profileId);
      activityByProfile = { ...activityByProfile, [profileId]: items };
    } catch {
      // Ignore transient errors
    }
  }

  function refreshCustomPresets() {
    return customPresetsApi.list().then((presets) => (customPresets = presets));
  }

  async function loadInitialData() {
    loadingProfiles = true;
    loadError = null;
    loadWarnings = [];
    try {
      const [cats, list, liveSessions, presets] = await Promise.all([
        profilesApi.listCategories(),
        profilesApi.listProfiles(),
        sessionsApi.listSessions(),
        refreshCustomPresets(),
      ]);
      categories = cats;
      profiles = list.profiles;
      loadWarnings = list.warnings;
      sessions = liveSessions;
      customPresets = presets;
      if (list.profiles.length > 0 && !selectedId) {
        selectedId = list.profiles[0].id;
        void refreshActivityFor(list.profiles[0].id);
      }
      if (isTauri()) {
        const pending = await sessionsApi.takePendingNavigation().catch(() => null);
        if (pending && list.profiles.some((p) => p.id === pending.profileId)) {
          selectedId = pending.profileId;
          selectTab(pending.tab);
          mainView = 'app';
          launchConflicts = null;
          if (pending.tab !== 'activity') void refreshActivityFor(pending.profileId);
        }
      }
    } catch (err) {
      loadError = err instanceof Error ? err.message : String(err);
    } finally {
      loadingProfiles = false;
    }
  }

  function selectProfile(id: string) {
    selectedId = id;
    selectTab('overview');
    mainView = 'app';
    sessionError = null;
    // The conflict dialog belongs to the profile it was computed for.
    launchConflicts = null;
    void refreshActivityFor(id);
  }

  function handleProfileCreated(created: AppProfile) {
    profiles = [...profiles, created].sort((a, b) =>
      a.name.toLowerCase().localeCompare(b.name.toLowerCase()),
    );
    selectedId = created.id;
    selectTab('overview');
    mainView = 'app';
  }

  function handleProfileUpdated(updated: AppProfile) {
    const previous = profiles.find((p) => p.id === updated.id);
    profiles = profiles
      .map((p) => (p.id === updated.id ? updated : p))
      .sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()));
    // A filesystem/own-dir change while the app runs only takes effect on the
    // next launch, so offer Restart in Activity. In-memory by design: the
    // offer is dropped on reload and when the session ends (effect at 145).
    const rulesChanged =
      previous &&
      (JSON.stringify(previous.sandbox.filesystem) !==
        JSON.stringify(updated.sandbox.filesystem) ||
        JSON.stringify(previous.ownDataDirs ?? []) !== JSON.stringify(updated.ownDataDirs ?? []) ||
        JSON.stringify(previous.ownDataDirsResolved ?? []) !==
          JSON.stringify(updated.ownDataDirsResolved ?? []));
    if (rulesChanged && sessions.some((s) => s.profileId === updated.id)) {
      restartPendingProfiles.add(updated.id);
    }
  }

  function handleProfileDeleted(deletedId: string) {
    const next = profiles.filter((p) => p.id !== deletedId);
    profiles = next;
    selectedId = next[0]?.id ?? null;
    selectTab('overview');
    mainView = 'app';
  }

  async function handleLaunchSelected() {
    if (!selectedProfile || launching) return;
    const targetId = selectedProfile.id;
    launching = true;
    sessionError = null;
    try {
      const conflicts = await sessionsApi.checkLaunchConflicts(targetId);
      if (conflicts.length > 0) {
        if (selectedId === targetId) launchConflicts = conflicts;
        return;
      }
      await sessionsApi.launchApp(targetId);
    } catch (err) {
      sessionError = err instanceof Error ? err.message : String(err);
    } finally {
      launching = false;
    }
  }

  async function handleResolveLaunchConflicts() {
    if (!selectedProfile || !launchConflicts) return;
    const targetId = selectedProfile.id;
    launching = true;
    sessionError = null;
    try {
      await sessionsApi.stopLaunchConflicts(targetId);
      await sessionsApi.launchApp(targetId);
      if (selectedId === targetId) launchConflicts = null;
    } catch (err) {
      sessionError = err instanceof Error ? err.message : String(err);
    } finally {
      launching = false;
    }
  }

  async function handleStopSelected() {
    if (!selectedProfile || launching) return;
    const targetId = selectedProfile.id;
    launching = true;
    sessionError = null;
    try {
      await sessionsApi.stopApp(targetId);
    } catch (err) {
      sessionError = err instanceof Error ? err.message : String(err);
    } finally {
      launching = false;
    }
  }

  async function handleReenableSandbox() {
    if (!selectedProfile || launching) return;
    const targetId = selectedProfile.id;
    launching = true;
    sessionError = null;
    try {
      await sessionsApi.stopApp(targetId);
      await sessionsApi.launchApp(targetId);
    } catch (err) {
      sessionError = err instanceof Error ? err.message : String(err);
    } finally {
      launching = false;
    }
  }

  async function toggleExpertMode(enabled: boolean) {
    if (!selectedProfile) return;
    try {
      handleProfileUpdated(await saveExpertMode(selectedProfile, enabled));
    } catch (err) {
      sessionError = err instanceof Error ? err.message : String(err);
    }
  }

  function handleGlobalKeydown(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') {
      e.preventDefault();
      searchInputRef?.focus();
    }
  }

  onMount(() => {
    void settingsStore.init().then(() => themeStore.init());
    void updatesStore.init().then((u) => unlisteners.push(u));
    void runCheckEnv();
    void loadInitialData();

    const unlisteners: Array<() => void> = [];

    void sessionsApi
      .onSessionsChanged((nextSessions) => {
        sessions = nextSessions;
      })
      .then((u) => unlisteners.push(u));

    void sessionsApi
      .onActivityBatch((batch) => {
        const grouped = new Map<string, ActivityEntry[]>();
        for (const entry of batch) {
          const arr = grouped.get(entry.profileId) ?? [];
          arr.push(entry);
          grouped.set(entry.profileId, arr);
        }
        const nextByProfile = { ...activityByProfile };
        for (const [pid, entries] of grouped) {
          nextByProfile[pid] = mergeActivityBatch(nextByProfile[pid] ?? [], entries);
        }
        activityByProfile = nextByProfile;
      })
      .then((u) => unlisteners.push(u));

    void sessionsApi
      .onProfileUpdated((updated) => {
        handleProfileUpdated(updated);
      })
      .then((u) => unlisteners.push(u));

    void sessionsApi
      .onOwnDirAllowed((allowed) => {
        ownDirAllowed = allowed;
      })
      .then((u) => unlisteners.push(u));

    void sessionsApi
      .onNavigate((nav) => {
        selectedId = nav.profileId;
        selectTab(nav.tab);
        mainView = 'app';
        launchConflicts = null;
        // selectTab already refreshes when navigating to Activity.
        if (nav.tab !== 'activity') void refreshActivityFor(nav.profileId);
      })
      .then((u) => unlisteners.push(u));

    if (isTauri()) {
      try {
        void listen<boolean>('sandbox-it://window-visibility', (ev) => {
          window.dispatchEvent(
            new CustomEvent('sandbox-it:window-visibility', { detail: { visible: ev.payload } }),
          );
        })
          .then((u) => unlisteners.push(u))
          .catch(() => {
            // Ignore if event listener is unavailable
          });

        void getCurrentWindow()
          .isVisible()
          .then((visible) => {
            if (!visible) {
              window.dispatchEvent(
                new CustomEvent('sandbox-it:window-visibility', { detail: { visible: false } }),
              );
            }
          })
          .catch(() => {
            // Ignore if unavailable
          });
      } catch {
        // Ignore if Tauri window/event APIs are unavailable
      }
    }

    return () => {
      for (const unlisten of unlisteners) {
        unlisten();
      }
    };
  });
</script>

<svelte:window onkeydown={handleGlobalKeydown} oncontextmenu={(e) => e.preventDefault()} />

{#if ownDirAllowed}
  <OwnDirAllowedModal allowed={ownDirAllowed} onDismiss={() => (ownDirAllowed = null)} />
{/if}

{#if launchConflicts && selectedProfile}
  <LaunchConflictModal
    appName={selectedProfile.name}
    conflicts={launchConflicts}
    onConfirm={handleResolveLaunchConflicts}
    onCancel={() => (launchConflicts = null)}
  />
{/if}

<div class="h-screen flex bg-background text-foreground overflow-hidden">
  <!-- Left Sidebar (Master) -->
  <aside class="w-64 shrink-0 border-r border-border bg-card/50 flex flex-col">
    <div class="h-12 px-3 border-b border-border flex items-center justify-between gap-2">
      <BrandLogo variant="horizontal" size={26} />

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

    <nav class="flex-1 min-h-0 overflow-auto p-1.5 space-y-0.5" aria-label="Configured applications">
      {#if loadingProfiles}
        <p class="px-2.5 py-2 text-xs text-muted-foreground">Loading applications…</p>
      {:else if filteredProfiles.length === 0}
        <p class="px-2.5 py-2 text-xs text-muted-foreground">
          {profiles.length === 0 ? 'No sandboxed apps yet.' : 'No matching apps.'}
        </p>
      {:else}
        {#each filteredProfiles as item (item.id)}
          {@const active = mainView === 'app' && selectedId === item.id}
          {@const live = sessions.find((s) => s.profileId === item.id)}
          <button
            type="button"
            onclick={() => selectProfile(item.id)}
            class="w-full text-left rounded-md px-2.5 py-2 transition-colors cursor-pointer {active
              ? 'bg-primary/12 text-foreground'
              : 'hover:bg-accent/60 text-foreground'}"
          >
            <div class="flex items-center justify-between gap-2">
              <div class="flex items-center gap-1.5 min-w-0">
                {#if live}
                  <span
                    class="size-2 rounded-full shrink-0 {live.mode === 'bypassed'
                      ? 'bg-destructive'
                      : 'bg-emerald-500'}"
                    title={live.mode === 'bypassed' ? 'Running unprotected' : 'Running protected'}
                  ></span>
                {/if}
                <AppIcon icon={item.icon} category={item.category} class="size-4 shrink-0" />
                <span class="text-xs font-medium truncate">{item.name}</span>
              </div>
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

    <div class="p-2 border-t border-border space-y-1">
      <UpdateBanner />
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
      <button
        type="button"
        onclick={() => (mainView = 'settings')}
        class="w-full flex items-center gap-2 rounded-md px-2.5 py-2 text-xs font-medium transition-colors cursor-pointer {mainView ===
        'settings'
          ? 'bg-primary/12 text-foreground'
          : 'text-muted-foreground hover:bg-accent/60 hover:text-foreground'}"
      >
        <Settings class="size-3.5" />
        Settings
      </button>
      <button
        type="button"
        onclick={() => (mainView = 'about')}
        class="w-full flex items-center gap-2 rounded-md px-2.5 py-2 text-xs font-medium transition-colors cursor-pointer {mainView ===
        'about'
          ? 'bg-primary/12 text-foreground'
          : 'text-muted-foreground hover:bg-accent/60 hover:text-foreground'}"
      >
        <Info class="size-3.5" />
        About
      </button>
    </div>
  </aside>

  <!-- Right Main Pane (Detail) -->
  <main class="relative flex-1 flex flex-col min-w-0 overflow-hidden">
    {#if bgMode !== 'off' && !splashActive}
      {#key bgMode}
        <WaveGridBackground staticMode={bgMode === 'static'} />
      {/key}
    {/if}
    <div class="relative z-10 flex-1 flex flex-col min-h-0 min-w-0 overflow-hidden">
      {#if loadWarnings.length > 0}
        <div
          class="shrink-0 border-b border-amber-500/40 bg-amber-500/10 px-5 py-2 text-xs flex items-start justify-between gap-3"
          role="alert"
        >
          <p class="text-amber-700 dark:text-amber-400">{loadWarnings.join(' ')}</p>
          <button
            type="button"
            class="text-amber-700 dark:text-amber-400 hover:underline cursor-pointer shrink-0"
            onclick={() => (loadWarnings = [])}
          >
            Dismiss
          </button>
        </div>
      {/if}
    {#if mainView === 'wizard'}
      <div class="flex-1 min-h-0 overflow-auto p-6">
        <AddAppWizard
          {categories}
          {isMacOS}
          onCreated={handleProfileCreated}
          onCancel={() => (mainView = 'app')}
        />
      </div>
    {:else if mainView === 'diagnostics'}
      <header
        class="h-12 px-5 border-b border-border bg-card/50 flex items-center justify-between gap-3 shrink-0"
      >
        <h2 class="text-sm font-semibold">System & Diagnostics</h2>
        <Button variant="outline" size="sm" onclick={runCheckEnv} disabled={envLoading}>
          <RefreshCw class="size-3.5 {envLoading ? 'animate-spin' : ''}" />
          Re-check
        </Button>
      </header>
      <div class="flex-1 min-h-0 overflow-auto p-5">
        <div class="max-w-4xl mx-auto space-y-4">
          <HostDiagnosticsCard result={envResult} error={envError} loading={envLoading} />
        </div>
      </div>
      {:else if mainView === 'settings'}
        <header class="h-12 px-5 border-b border-border bg-card/50 flex items-center shrink-0">
          <h2 class="text-sm font-semibold">Settings</h2>
        </header>
        <div class="flex-1 min-h-0 overflow-auto p-5">
          <SettingsPage />
        </div>
      {:else if mainView === 'about'}
        <header class="h-12 px-5 border-b border-border bg-card/50 flex items-center shrink-0">
          <h2 class="text-sm font-semibold">About</h2>
        </header>
        <div class="flex-1 min-h-0 overflow-auto p-5">
          <AboutPage />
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
            class="size-12 rounded-xl bg-primary/10 mx-auto flex items-center justify-center"
          >
            <BrandLogo variant="mark" size={34} />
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
            <div class="flex items-center gap-2 flex-wrap">
              <AppIcon icon={selectedProfile.icon} category={selectedProfile.category} class="size-5" />
              <h2 class="text-base font-semibold truncate">{selectedProfile.name}</h2>
              <Badge variant="outline">{selectedPresetLabel}</Badge>
              {#if selectedProfile.customized}
                <Badge variant="secondary">Customized</Badge>
              {/if}
              {#if selectedSession}
                {#if selectedSession.mode === 'bypassed'}
                  <Badge variant="destructive">
                    <ShieldAlert class="size-3" />
                    Unprotected · PID {selectedSession.pid}
                  </Badge>
                {:else}
                  <Badge variant="success">
                    Protected · PID {selectedSession.pid}
                  </Badge>
                {/if}
              {/if}
            </div>
            <p class="text-[11px] font-mono text-muted-foreground truncate mt-0.5">
              {selectedProfile.target.command}
            </p>
          </div>

          <div class="flex items-center gap-1.5 shrink-0">
            {#if selectedSession}
              {#if selectedSession.mode === 'bypassed'}
                <Button size="sm" onclick={handleReenableSandbox} disabled={launching}>
                  <ShieldCheck class="size-3.5" />
                  Re-enable Sandbox
                </Button>
              {/if}
              <Button variant="outline" size="sm" onclick={handleStopSelected} disabled={launching}>
                <Square class="size-3.5" />
                Stop
              </Button>
            {:else}
              <Button size="sm" onclick={handleLaunchSelected} disabled={launching}>
                <Play class="size-3.5" />
                {launching ? 'Starting…' : 'Launch'}
              </Button>
            {/if}
          </div>
        </div>

        {#if sessionError}
          <div
            class="rounded-md border border-destructive/30 bg-destructive/10 px-3 py-2 text-xs text-destructive"
          >
            {sessionError}
          </div>
        {/if}

        <div class="flex items-center gap-2">
          <Button
            variant="ghost"
            size="icon"
            class="size-7 shrink-0"
            aria-label="Previous tab"
            disabled={activeTab === TABS[0].id}
            onclick={() => stepTab(-1)}
          >
            <ChevronLeft class="size-4 text-muted-foreground" />
          </Button>
          <nav
            bind:this={tabNav}
            class="flex items-center gap-1 -mb-px overflow-x-auto no-scrollbar"
            aria-label="Application sections"
          >
            {#each TABS as tab (tab.id)}
            <button
              type="button"
              data-tab={tab.id}
              onclick={() => selectTab(tab.id)}
              class="inline-flex items-center gap-1.5 px-3 py-2 text-xs font-medium whitespace-nowrap border-b-2 transition-colors cursor-pointer {activeTab ===
              tab.id
                ? 'border-primary text-foreground'
                : 'border-transparent text-muted-foreground hover:text-foreground'}"
            >
              <span>{tab.label}</span>
              {#if tab.id === 'activity' && selectedBlockedCount > 0}
                <Badge variant="destructive" class="px-1.5 py-0 text-[10px]">
                  {selectedBlockedCount}
                </Badge>
              {/if}
            </button>
          {/each}
          </nav>
          <Button
            variant="ghost"
            size="icon"
            class="size-7 shrink-0"
            aria-label="Next tab"
            disabled={activeTab === TABS[TABS.length - 1].id}
            onclick={() => stepTab(1)}
          >
            <ChevronRight class="size-4 text-muted-foreground" />
          </Button>
          <div class="ml-auto flex items-center gap-1.5 shrink-0">
            <span class="text-[11px] text-muted-foreground">Expert</span>
            <Switch
              aria-label="Expert mode"
              checked={selectedProfile.expertMode ?? false}
              onchange={toggleExpertMode}
            />
          </div>
        </div>
      </header>

      <div class="flex-1 min-h-0 overflow-auto p-5">
        <div class="max-w-3xl mx-auto">
          {#key selectedProfile.id}
            {#if activeTab === 'overview'}
            <OverviewTab
              profile={selectedProfile}
              category={selectedCategoryDef}
              categories={categories}
              {isLinux}
              isRunning={Boolean(selectedSession)}
              customPresets={customPresets}
              baseline={sandboxBaseline ?? selectedProfile.sandbox}
              presetBaselines={presetBaselines}
              onUpdated={handleProfileUpdated}
              onNavigateTab={selectTab}
              onCustomPresetsChanged={refreshCustomPresets}
            />
          {:else if activeTab === 'files'}
            <FilesTab
              profile={selectedProfile}
              expertMode={selectedProfile.expertMode ?? false}
              {isMacOS}
              baseline={sandboxBaseline ?? selectedProfile.sandbox}
              onUpdated={handleProfileUpdated}
            />
          {:else if activeTab === 'network'}
            <NetworkTab
              profile={selectedProfile}
              expertMode={selectedProfile.expertMode ?? false}
              {isMacOS}
              baseline={sandboxBaseline ?? selectedProfile.sandbox}
              onUpdated={handleProfileUpdated}
            />
          {:else if activeTab === 'hardware'}
            <HardwareTab
              profile={selectedProfile}
              expertMode={selectedProfile.expertMode ?? false}
              {isMacOS}
              baseline={sandboxBaseline ?? selectedProfile.sandbox}
              onUpdated={handleProfileUpdated}
            />
          {:else if activeTab === 'credentials'}
            <CredentialsTab
              profile={selectedProfile}
              {isMacOS}
              baseline={sandboxBaseline ?? selectedProfile.sandbox}
              onUpdated={handleProfileUpdated}
            />
          {:else if activeTab === 'activity'}
            <ActivityTab
              profile={selectedProfile}
              entries={selectedActivity}
              isRunning={Boolean(selectedSession)}
              restartPending={restartPendingProfiles.has(selectedProfile.id)}
              onMarkRestartPending={() => {
                if (selectedProfile) restartPendingProfiles.add(selectedProfile.id);
              }}
              onClearRestartPending={() => {
                if (selectedProfile) restartPendingProfiles.delete(selectedProfile.id);
              }}
              onCleared={() => {
                if (selectedProfile) {
                  activityByProfile = { ...activityByProfile, [selectedProfile.id]: [] };
                }
              }}
            />
          {:else if activeTab === 'launch'}
            <LaunchTab
              profile={selectedProfile}
              {isMacOS}
              onUpdated={handleProfileUpdated}
              onDeleted={handleProfileDeleted}
            />
          {/if}
          {/key}
        </div>
      </div>
    {/if}
    </div>
  </main>
  <ReleaseNotesOverlay />
</div>
