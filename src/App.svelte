<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { Palette, RefreshCw, ShieldCheck } from '@lucide/svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Badge from '$lib/components/ui/badge/Badge.svelte';
  import HostDiagnosticsCard from '$lib/components/HostDiagnosticsCard.svelte';
  import { themeStore } from '$lib/theme.svelte';
  import type { CheckEnvResult, ThemeMode } from '$lib/types/sandbox';

  let envResult = $state<CheckEnvResult | null>(null);
  let envError = $state<string | null>(null);
  let loading = $state<boolean>(false);

  const themeOptions: Array<{ value: ThemeMode; label: string }> = [
    { value: 'system-full', label: 'System (Full)' },
    { value: 'system-accent', label: 'System (Accent)' },
    { value: 'light', label: 'Light' },
    { value: 'dark', label: 'Dark' },
  ];

  async function runCheckEnv() {
    loading = true;
    envError = null;
    try {
      envResult = await invoke<CheckEnvResult>('check_env');
    } catch (err) {
      envError = err instanceof Error ? err.message : String(err);
      envResult = null;
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    void themeStore.init();
    void runCheckEnv();
  });
</script>

<div class="min-h-screen flex flex-col bg-background text-foreground">
  <header
    class="h-12 px-4 border-b border-border bg-card/70 backdrop-blur-xs flex items-center justify-between gap-3"
  >
    <div class="flex items-center gap-2">
      <div class="size-7 rounded-md bg-primary text-primary-foreground flex items-center justify-center">
        <ShieldCheck class="size-4" />
      </div>
      <div>
        <h1 class="text-sm font-semibold leading-tight">Sandbox-It</h1>
        <p class="text-[11px] text-muted-foreground leading-tight">
          Foundation Scaffold · Milestone 1
        </p>
      </div>
    </div>

    <div class="flex items-center gap-2">
      <div class="flex items-center gap-1.5">
        <Palette class="size-3.5 text-muted-foreground" />
        <label class="sr-only" for="theme-mode-select">Theme mode</label>
        <select
          id="theme-mode-select"
          class="h-8 rounded-md border border-input bg-card px-2 text-xs text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          value={themeStore.mode}
          onchange={(e) => themeStore.setMode((e.currentTarget as HTMLSelectElement).value as ThemeMode)}
        >
          {#each themeOptions as option}
            <option value={option.value}>{option.label}</option>
          {/each}
        </select>
      </div>

      <Button variant="outline" size="sm" onclick={runCheckEnv} disabled={loading}>
        <RefreshCw class="size-3.5 {loading ? 'animate-spin' : ''}" />
        Re-check
      </Button>
    </div>
  </header>

  <main class="flex-1 p-4 max-w-4xl w-full mx-auto space-y-4">
    <div class="flex items-center justify-between">
      <p class="text-xs text-muted-foreground">
        Detected system theme source:
      </p>
      <Badge variant="outline">{themeStore.sourceLabel}</Badge>
    </div>

    <HostDiagnosticsCard result={envResult} error={envError} {loading} />
  </main>
</div>
