<script lang="ts">
  import {
    AlertTriangle,
    CheckCircle2,
    ChevronDown,
    ChevronRight,
    Cpu,
    Monitor,
    Volume2,
    XCircle,
  } from '@lucide/svelte';
  import Badge from '$lib/components/ui/badge/Badge.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import type { CheckEnvResult } from '$lib/types/sandbox';

  interface Props {
    result: CheckEnvResult | null;
    error: string | null;
    loading: boolean;
  }

  let { result, error, loading }: Props = $props();
  let showRawJson = $state(false);

  const hasErrors = $derived((result?.dependencies.errors.length ?? 0) > 0);
  const hasWarnings = $derived(
    (result?.dependencies.warnings.length ?? 0) > 0 ||
      Boolean(result?.hostEnvironment.linux?.usernsRestricted),
  );
</script>

<Card class="p-4 space-y-4">
  <div class="flex items-center justify-between gap-2">
    <div>
      <h2 class="text-sm font-semibold">Sandbox Engine & Host Readiness</h2>
      <p class="text-xs text-muted-foreground">
        Checks your local system requirements via <code>srt-sidecar --check-env</code>.
      </p>
    </div>

    {#if loading}
      <Badge variant="secondary">Checking…</Badge>
    {:else if error || hasErrors}
      <Badge variant="destructive">
        <XCircle class="size-3" />
        Action needed
      </Badge>
    {:else if hasWarnings}
      <Badge variant="warning">
        <AlertTriangle class="size-3" />
        Ready with notes
      </Badge>
    {:else if result}
      <Badge variant="success">
        <CheckCircle2 class="size-3" />
        Ready · v{result.version}
      </Badge>
    {/if}
  </div>

  {#if error}
    <div
      class="rounded-md border border-destructive/30 bg-destructive/10 p-3 text-xs text-destructive"
    >
      <p class="font-medium">Could not run sandbox environment check</p>
      <p class="mt-1 opacity-90">{error}</p>
    </div>
  {:else if result}
    {#if result.dependencies.errors.length > 0}
      <div
        class="rounded-md border border-destructive/30 bg-destructive/10 p-3 text-xs text-destructive space-y-1"
      >
        <p class="font-medium">Missing requirements</p>
        {#each result.dependencies.errors as item}
          <p>• {item}</p>
        {/each}
      </div>
    {/if}

    {#if result.hostEnvironment.linux?.usernsRestricted}
      <div
        class="rounded-md border border-amber-500/30 bg-amber-500/10 p-3 text-xs text-amber-800 dark:text-amber-300 space-y-1"
      >
        <p class="font-medium">Unprivileged user namespaces are restricted by AppArmor</p>
        <p>
          Ubuntu 24.04+ restricts unprivileged <code>bwrap</code> by default. Create an AppArmor
          profile for <code>bwrap</code> or relax
          <code>kernel.apparmor_restrict_unprivileged_userns</code> to enable sandboxing.
        </p>
      </div>
    {/if}

    {#if result.dependencies.warnings.length > 0}
      <div
        class="rounded-md border border-amber-500/30 bg-amber-500/10 p-3 text-xs text-amber-800 dark:text-amber-300 space-y-1"
      >
        <p class="font-medium">Environment notes</p>
        {#each result.dependencies.warnings as item}
          <p>• {item}</p>
        {/each}
      </div>
    {/if}

    <div class="grid grid-cols-1 sm:grid-cols-3 gap-2.5">
      <div class="rounded-md border border-border bg-background/60 p-2.5 space-y-1">
        <div class="flex items-center gap-1.5 text-xs font-medium text-muted-foreground">
          <Monitor class="size-3.5" />
          Platform & Display
        </div>
        <p class="text-xs font-medium capitalize">
          {result.hostEnvironment.platform}
          {#if result.hostEnvironment.linux?.wslVersion}
            (WSL{result.hostEnvironment.linux.wslVersion})
          {/if}
        </p>
        {#if result.hostEnvironment.linux}
          <p class="text-[11px] text-muted-foreground">
            Display: {result.hostEnvironment.linux.displayServer}
          </p>
        {/if}
      </div>

      <div class="rounded-md border border-border bg-background/60 p-2.5 space-y-1">
        <div class="flex items-center gap-1.5 text-xs font-medium text-muted-foreground">
          <Volume2 class="size-3.5" />
          Audio & Portals
        </div>
        {#if result.hostEnvironment.linux}
          <p class="text-xs font-medium capitalize">
            {result.hostEnvironment.linux.audioDaemon}
          </p>
          <p class="text-[11px] text-muted-foreground">
            D-Bus session: {result.hostEnvironment.linux.dbusSessionSocket ? 'Available' : 'None'}
          </p>
        {:else}
          <p class="text-xs font-medium">Native macOS</p>
        {/if}
      </div>

      <div class="rounded-md border border-border bg-background/60 p-2.5 space-y-1">
        <div class="flex items-center gap-1.5 text-xs font-medium text-muted-foreground">
          <Cpu class="size-3.5" />
          Hardware Devices
        </div>
        {#if result.hostEnvironment.linux}
          <p class="text-xs font-medium">
            GPU: {result.hostEnvironment.linux.gpuDevices.length} node(s)
          </p>
          <p class="text-[11px] text-muted-foreground">
            Camera: {result.hostEnvironment.linux.videoDevices.length} device(s)
          </p>
        {:else}
          <p class="text-xs font-medium">Seatbelt managed</p>
        {/if}
      </div>
    </div>

    <div class="pt-1 border-t border-border">
      <button
        type="button"
        class="inline-flex items-center gap-1 text-xs text-muted-foreground hover:text-foreground transition-colors cursor-pointer"
        onclick={() => (showRawJson = !showRawJson)}
      >
        {#if showRawJson}
          <ChevronDown class="size-3.5" />
        {:else}
          <ChevronRight class="size-3.5" />
        {/if}
        Raw diagnostics JSON
      </button>

      {#if showRawJson}
        <pre
          class="mt-2 max-h-64 overflow-auto rounded-md border border-border bg-muted/50 p-2.5 text-[11px] leading-relaxed"
        >{JSON.stringify(result, null, 2)}</pre>
      {/if}
    </div>
  {/if}
</Card>
