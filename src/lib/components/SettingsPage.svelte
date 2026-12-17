<script lang="ts">
  import { ChevronDown, Palette, RotateCcw } from '@lucide/svelte';
  import Badge from '$lib/components/ui/badge/Badge.svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import Switch from '$lib/components/ui/switch/Switch.svelte';
  import { MAX_SCALE, MIN_SCALE } from '$lib/settings';
  import { settingsStore } from '$lib/settings.svelte';
  import { themeStore } from '$lib/theme.svelte';
  import type { ThemeMode } from '$lib/types/sandbox';

  let { isMacOS }: { isMacOS: boolean } = $props();

  const themeOptions: Array<{ value: ThemeMode; label: string }> = [
    { value: 'system-full', label: 'System (Full)' },
    { value: 'system-accent', label: 'System (Accent)' },
    { value: 'light', label: 'Light' },
    { value: 'dark', label: 'Dark' },
  ];

  function handleScaleInput(e: Event) {
    settingsStore.setScale(Number((e.currentTarget as HTMLInputElement).value), false);
  }

  function handleScaleCommit(e: Event) {
    settingsStore.setScale(Number((e.currentTarget as HTMLInputElement).value));
  }
</script>

<div class="max-w-2xl mx-auto space-y-4">
  <Card class="p-5 space-y-4">
    <div>
      <h3 class="text-sm font-semibold">Interface</h3>
      <p class="text-xs text-muted-foreground mt-0.5">
        Scale the size of all content — text, spacing, and icons. The window size stays the same.
      </p>
    </div>

    <div class="flex flex-wrap items-center gap-3">
      <input
        type="range"
        min={MIN_SCALE}
        max={MAX_SCALE}
        step="0.05"
        value={settingsStore.scale}
        oninput={handleScaleInput}
        onchange={handleScaleCommit}
        aria-label="Interface scale"
        class="flex-1 min-w-28 accent-(--primary) cursor-pointer"
      />
      <span class="text-xs tabular-nums w-10 text-right text-muted-foreground">
        {Math.round(settingsStore.scale * 100)}%
      </span>
      <Button
        variant="outline"
        size="sm"
        onclick={() => settingsStore.setScale(1)}
        disabled={settingsStore.scale === 1}
      >
        <RotateCcw class="size-3.5" />
        Reset
      </Button>
    </div>
  </Card>

  <Card class="p-5 space-y-3">
    <div>
      <h3 class="text-sm font-semibold">Appearance</h3>
      <p class="text-xs text-muted-foreground mt-0.5">
        How the interface picks up your system theme and accent.
      </p>
    </div>

    <div class="flex items-center justify-between gap-3">
      <div class="flex items-center gap-1.5 min-w-0">
        <Palette class="size-3.5 text-muted-foreground" />
        <label class="sr-only" for="theme-mode-select">Theme mode</label>
        <div class="relative">
          <select
            id="theme-mode-select"
            class="h-8 rounded-md border border-input bg-card px-2 pr-7 text-xs text-foreground appearance-none focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
            value={themeStore.mode}
            onchange={(e) =>
              themeStore.setMode((e.currentTarget as HTMLSelectElement).value as ThemeMode)}
          >
            {#each themeOptions as option (option.value)}
              <option value={option.value}>{option.label}</option>
            {/each}
          </select>
          <ChevronDown
            class="size-3.5 text-muted-foreground absolute right-2 top-1/2 -translate-y-1/2 pointer-events-none"
          />
        </div>
      </div>
      <Badge variant="outline">{themeStore.sourceLabel}</Badge>
    </div>
  </Card>

  <Card class="p-5 space-y-3">
    <div>
      <h3 class="text-sm font-semibold">Application</h3>
      <p class="text-xs text-muted-foreground mt-0.5">
        How Sandbox-It behaves on this machine.
      </p>
    </div>

    {#if !isMacOS}
      <div class="flex items-center justify-between gap-3">
        <div class="min-w-0">
          <p class="text-xs font-medium">Start on login</p>
          <p class="text-xs text-muted-foreground">
            Launch Sandbox-It automatically when you sign in.
          </p>
        </div>
        <Switch
          checked={settingsStore.appSettings.start_on_login}
          aria-label="Start on login"
          onchange={(checked) => void settingsStore.setAppSetting('start_on_login', checked)}
        />
      </div>
    {/if}

    <div class="flex items-center justify-between gap-3">
      <div class="min-w-0">
        <p class="text-xs font-medium">Start hidden</p>
        <p class="text-xs text-muted-foreground">Start tray-only — no window appears.</p>
      </div>
      <Switch
        checked={settingsStore.appSettings.start_hidden}
        aria-label="Start hidden"
        onchange={(checked) => void settingsStore.setAppSetting('start_hidden', checked)}
      />
    </div>

    <div class="flex items-center justify-between gap-3">
      <div class="min-w-0">
        <p class="text-xs font-medium">Close to tray</p>
        <p class="text-xs text-muted-foreground">
          Closing the window keeps Sandbox-It and running apps in the background.
        </p>
      </div>
      <Switch
        checked={settingsStore.appSettings.close_to_tray}
        aria-label="Close to tray"
        onchange={(checked) => void settingsStore.setAppSetting('close_to_tray', checked)}
      />
    </div>
  </Card>
</div>