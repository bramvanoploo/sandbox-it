<script lang="ts">
  import { Palette, RotateCcw } from '@lucide/svelte';
  import Badge from '$lib/components/ui/badge/Badge.svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import DevSettingsCard from '$lib/components/DevSettingsCard.svelte';
  import Select from '$lib/components/ui/select/Select.svelte';
  import Switch from '$lib/components/ui/switch/Switch.svelte';
  import { MAX_SCALE, MIN_SCALE, type BackgroundAnimationMode } from '$lib/settings';
  import { settingsStore } from '$lib/settings.svelte';
  import { themeStore } from '$lib/theme.svelte';
  import type { ThemeMode } from '$lib/types/sandbox';

  const themeOptions = $derived<Array<{ value: ThemeMode; label: string }>>([
    ...(themeStore.hasSystemPalette
      ? [
          { value: 'system-full' as ThemeMode, label: 'System (Full)' },
          { value: 'system-accent' as ThemeMode, label: 'System (Accent)' },
        ]
      : [{ value: 'system-full' as ThemeMode, label: 'System' }]),
    { value: 'light', label: 'Light' },
    { value: 'dark', label: 'Dark' },
    { value: 'sudo-systems-dark', label: 'Sudo Systems (Dark)' },
    { value: 'sudo-systems-light', label: 'Sudo Systems (Light)' },
  ]);

  const selectedThemeMode = $derived<ThemeMode>(
    !themeStore.hasSystemPalette && themeStore.mode === 'system-accent'
      ? 'system-full'
      : themeStore.mode,
  );

  const backgroundOptions: Array<{ value: BackgroundAnimationMode; label: string }> = [
    { value: 'animated', label: 'Animated' },
    { value: 'static', label: 'Static' },
    { value: 'off', label: 'Off' },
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
        <Select
          id="theme-mode-select"
          class="w-48"
          options={themeOptions}
          value={selectedThemeMode}
          onchange={(v) => themeStore.setMode(v as ThemeMode)}
        />
      </div>
      <Badge variant="outline">{themeStore.sourceLabel}</Badge>
    </div>

    <div class="flex items-center justify-between gap-3 pt-1">
      <div class="min-w-0">
        <p class="text-xs font-medium">Background</p>
        <p class="text-xs text-muted-foreground">
          Wave grid behind application pages. The loading screen stays animated.
        </p>
      </div>
      <label class="sr-only" for="background-animation-select">Background animation</label>
      <Select
        id="background-animation-select"
        class="w-36 shrink-0"
        options={backgroundOptions}
        value={settingsStore.appSettings.background_animation}
        onchange={(v) =>
          void settingsStore.setAppSetting('background_animation', v as BackgroundAnimationMode)}
      />
    </div>
  </Card>

  <Card class="p-5 space-y-3">
    <div>
      <h3 class="text-sm font-semibold">Application</h3>
      <p class="text-xs text-muted-foreground mt-0.5">
        How Sandbox-It behaves on this machine.
      </p>
    </div>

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

    <div class="flex items-center justify-between gap-3">
      <div class="min-w-0">
        <p class="text-xs font-medium">Per-app tray icons</p>
        <p class="text-xs text-muted-foreground">
          Show one tray icon per running app (app icon with a shield badge). The main icon
          returns when all apps exit.
        </p>
      </div>
      <Switch
        checked={settingsStore.appSettings.per_app_tray_icons}
        aria-label="Per-app tray icons"
        onchange={(checked) => void settingsStore.setAppSetting('per_app_tray_icons', checked)}
      />
    </div>

    <div class="flex items-center justify-between gap-3">
      <div class="min-w-0">
        <p class="text-xs font-medium">Check for updates</p>
        <p class="text-xs text-muted-foreground">
          Check GitHub for new releases periodically and notify when one is available.
        </p>
      </div>
      <Switch
        checked={settingsStore.appSettings.update_checks}
        aria-label="Check for updates"
        onchange={(checked) => void settingsStore.setAppSetting('update_checks', checked)}
      />
    </div>
  </Card>

  <DevSettingsCard />
</div>