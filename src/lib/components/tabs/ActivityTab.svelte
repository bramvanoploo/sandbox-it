<script lang="ts">
  import { ArrowDownUp, Info, Search } from '@lucide/svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import Input from '$lib/components/ui/input/Input.svelte';
  import type { AppProfile } from '$lib/types/profile';

  interface Props {
    profile: AppProfile;
    isLinux: boolean;
  }

  let { profile, isLinux }: Props = $props();

  type OutcomeFilter = 'all' | 'blocked' | 'allowed';
  type EventTypeFilter = 'network' | 'files' | 'system' | 'session';

  let outcome = $state<OutcomeFilter>('all');
  let selectedTypes = $state<Set<EventTypeFilter>>(
    new Set(['network', 'files', 'system', 'session']),
  );
  let keyword = $state('');
  let newestFirst = $state(true);

  const linuxFilesTelemetryLimited = $derived.by(() => {
    if (!isLinux) return false;
    const c = profile.sandbox.capabilities;
    if (!c) return false;
    return c.display || c.audioPlayback || c.audioCapture || c.desktopPortals;
  });

  function toggleType(kind: EventTypeFilter) {
    const next = new Set(selectedTypes);
    if (next.has(kind)) {
      if (next.size > 1) next.delete(kind);
    } else {
      next.add(kind);
    }
    selectedTypes = next;
  }
</script>

<div class="space-y-4">
  <Card class="p-4 space-y-3">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <!-- Outcome filter -->
      <div class="inline-flex rounded-md border border-border bg-muted/60 p-0.5">
        {#each [
          { id: 'all' as const, label: 'All' },
          { id: 'blocked' as const, label: 'Blocked' },
          { id: 'allowed' as const, label: 'Allowed' },
        ] as item}
          <button
            type="button"
            onclick={() => (outcome = item.id)}
            class="rounded px-2.5 py-1 text-xs font-medium transition-colors cursor-pointer {outcome ===
            item.id
              ? 'bg-card text-foreground shadow-xs'
              : 'text-muted-foreground hover:text-foreground'}"
          >
            {item.label}
          </button>
        {/each}
      </div>

      <!-- Timestamp sort -->
      <Button
        variant="outline"
        size="sm"
        onclick={() => (newestFirst = !newestFirst)}
      >
        <ArrowDownUp class="size-3.5" />
        {newestFirst ? 'Newest first' : 'Oldest first'}
      </Button>
    </div>

    <!-- Event type chips + keyword search -->
    <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2">
      <div class="flex flex-wrap items-center gap-1.5">
        {#each [
          { id: 'network' as const, label: 'Network' },
          { id: 'files' as const, label: 'Files' },
          { id: 'system' as const, label: 'System & Devices' },
          { id: 'session' as const, label: 'Session & Rules' },
        ] as chip}
          {@const active = selectedTypes.has(chip.id)}
          <button
            type="button"
            onclick={() => toggleType(chip.id)}
            class="rounded-full border px-2.5 py-0.5 text-[11px] font-medium transition-colors cursor-pointer {active
              ? 'border-primary bg-primary/10 text-foreground'
              : 'border-border text-muted-foreground hover:text-foreground'}"
          >
            {chip.label}
          </button>
        {/each}
      </div>

      <div class="relative w-full sm:w-56">
        <Search
          class="size-3.5 text-muted-foreground absolute left-2.5 top-1/2 -translate-y-1/2 pointer-events-none"
        />
        <Input bind:value={keyword} placeholder="Filter by domain, path…" class="pl-8" />
      </div>
    </div>

    {#if linuxFilesTelemetryLimited && selectedTypes.has('files')}
      <div
        class="rounded-md border border-border bg-muted/50 px-3 py-2 text-[11px] text-muted-foreground flex items-center gap-2"
      >
        <Info class="size-3.5 shrink-0" />
        File blocking is enforced by the sandbox, though live file-block telemetry is unavailable on
        Linux while Display or Audio capabilities are active.
      </div>
    {/if}

    <div class="rounded-md border border-dashed border-border py-10 px-4 text-center space-y-1">
      <p class="text-xs font-medium">No activity events recorded yet for {profile.name}</p>
      <p class="text-[11px] text-muted-foreground">
        Live blocked and allowed events will stream here once Milestone 4 session launching is
        connected.
      </p>
    </div>
  </Card>
</div>
