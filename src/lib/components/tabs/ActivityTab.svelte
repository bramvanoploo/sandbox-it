<script lang="ts">
  import {
    ArrowDownUp,
    Ban,
    Check,
    ChevronDown,
    ChevronRight,
    RotateCcw,
    Search,
    Trash2,
  } from '@lucide/svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import Badge from '$lib/components/ui/badge/Badge.svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import Input from '$lib/components/ui/input/Input.svelte';
  import Menu from '$lib/components/ui/menu/Menu.svelte';
  import { hasReadAccess } from '$lib/app-compat';
  import { filterAndSortActivity, groupActivity, sessionsApi, type ActivityGroup } from '$lib/api/sessions';
  import type { AppProfile } from '$lib/types/profile';
  import type { ActivityEntry, ActivityKind, PathGrant } from '$lib/types/session';

  type GrantMenuItem = { value: PathGrant; label: string };

  const READ_BLOCKED_GRANTS: GrantMenuItem[] = [
    { value: 'read', label: 'Allow read' },
    { value: 'read_write', label: 'Allow read and write' },
  ];
  const HIDDEN_PATH_GRANTS: GrantMenuItem[] = [
    { value: 'write', label: 'Allow write' },
    { value: 'read_write', label: 'Allow read and write' },
  ];

  interface Props {
    profile: AppProfile;
    entries: ActivityEntry[];
    isRunning: boolean;
    restartPending?: boolean;
    onMarkRestartPending?: () => void;
    onClearRestartPending?: () => void;
    onCleared: () => void;
  }

  let {
    profile,
    entries,
    isRunning,
    restartPending = false,
    onMarkRestartPending,
    onClearRestartPending,
    onCleared,
  }: Props = $props();

  type OutcomeFilter = 'all' | 'blocked' | 'allowed';

  const VISIBLE_STEP = 200;

  let outcome = $state<OutcomeFilter>('all');
  // SvelteSet is reactive without a $state wrapper.
  let selectedTypes = new SvelteSet<ActivityKind>(['network', 'files', 'system', 'session', 'backend']);
  let keyword = $state('');
  let newestFirst = $state(true);
  let visibleLimit = $state(VISIBLE_STEP);
  let inFlightTarget = $state<string | null>(null);
  let restarting = $state(false);
  let actionMessage = $state<string | null>(null);

  const filteredEntries = $derived(
    filterAndSortActivity(entries, {
      outcome,
      kinds: selectedTypes,
      keyword,
      newestFirst,
    }),
  );

  const groups = $derived(groupActivity(filteredEntries, newestFirst));
  const visibleGroups = $derived(groups.slice(0, visibleLimit));
  const remainingCount = $derived(Math.max(0, groups.length - visibleGroups.length));
  let expanded = new SvelteSet<string>();

  // Expansion belongs to the profile it was made in; a switch starts clean.
  $effect(() => {
    profile.id;
    expanded.clear();
  });

  function toggleType(kind: ActivityKind) {
    if (selectedTypes.has(kind)) {
      if (selectedTypes.size > 1) selectedTypes.delete(kind);
    } else {
      selectedTypes.add(kind);
    }
  }

  function toggleExpanded(key: string) {
    if (expanded.has(key)) expanded.delete(key);
    else expanded.add(key);
  }

  async function applyRule(entry: ActivityEntry) {
    if (entry.kind !== 'network') return;
    inFlightTarget = entry.target;
    actionMessage = null;
    try {
      if (entry.outcome === 'blocked') {
        await sessionsApi.allowBlockedDomain(profile.id, entry.target, true);
        actionMessage = `Allowed ${entry.target} in ${profile.name}'s rules.`;
      } else if (entry.outcome === 'allowed') {
        await sessionsApi.denyBlockedDomain(profile.id, entry.target, true);
        actionMessage = `Blocked ${entry.target} in ${profile.name}'s rules.`;
      }
    } catch (err) {
      actionMessage = err instanceof Error ? err.message : String(err);
    } finally {
      inFlightTarget = null;
    }
  }

  async function allowPath(entry: ActivityEntry, grant: PathGrant) {
    inFlightTarget = entry.target;
    actionMessage = null;
    try {
      const changed = await sessionsApi.allowBlockedPath(profile.id, entry.target, grant);
      if (changed) {
        // Filesystem enforcement (bwrap binds / Seatbelt) is fixed at launch —
        // unlike network rules, this grant only takes effect on the next launch.
        actionMessage = `Allowed ${entry.target} in ${profile.name}'s rules — applies on next launch.`;
        onMarkRestartPending?.();
      } else {
        actionMessage = `${entry.target} is already allowed in ${profile.name}'s rules.`;
      }
    } catch (err) {
      actionMessage = err instanceof Error ? err.message : String(err);
    } finally {
      inFlightTarget = null;
    }
  }

  async function restartApp() {
    restarting = true;
    actionMessage = null;
    try {
      await sessionsApi.restartApp(profile.id);
      onClearRestartPending?.();
      actionMessage = `${profile.name} restarted with the new rules.`;
    } catch (err) {
      actionMessage = err instanceof Error ? err.message : String(err);
    } finally {
      restarting = false;
    }
  }

  async function clearLog() {
    await sessionsApi.clearActivity(profile.id);
    expanded.clear();
    onCleared();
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
        ] as item (item.id)}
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

      <div class="flex items-center gap-1.5">
        {#if isRunning && restartPending}
          <Button
            variant="outline"
            size="sm"
            disabled={restarting}
            onclick={restartApp}
          >
            <RotateCcw class="size-3.5" />
            Restart {profile.name}
          </Button>
        {/if}
        <Button
          variant="outline"
          size="sm"
          onclick={() => (newestFirst = !newestFirst)}
        >
          <ArrowDownUp class="size-3.5" />
          {newestFirst ? 'Newest first' : 'Oldest first'}
        </Button>
        {#if entries.length > 0}
          <Button variant="ghost" size="sm" onclick={clearLog}>
            <Trash2 class="size-3.5" />
            Clear
          </Button>
        {/if}
      </div>
    </div>

    <!-- Event type chips + keyword search -->
    <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2">
      <div class="flex flex-wrap items-center gap-1.5">
        {#each [
          { id: 'network' as const, label: 'Network' },
          { id: 'files' as const, label: 'Files' },
          { id: 'system' as const, label: 'System & Devices' },
          { id: 'session' as const, label: 'Session & Rules' },
          { id: 'backend' as const, label: 'Backend' },
        ] as chip (chip.id)}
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

    {#if actionMessage}
      <div class="rounded-md border border-border bg-muted/50 px-3 py-2 text-xs">
        {actionMessage}
      </div>
    {/if}

    {#if visibleGroups.length === 0}
      <div class="rounded-md border border-dashed border-border py-10 px-4 text-center space-y-1">
        <p class="text-xs font-medium">
          {entries.length === 0
            ? `No activity events recorded yet for ${profile.name}`
            : 'No events match your current filters'}
        </p>
        <p class="text-[11px] text-muted-foreground">
          Launch {profile.name} to see live blocked and allowed events here.
        </p>
      </div>
    {:else}
      <div class="max-h-96 overflow-auto divide-y divide-border rounded-md border border-border bg-muted/60">
        {#snippet groupContent(group: ActivityGroup, rep: ActivityEntry, multi: boolean)}
          {#if multi}
            {#if expanded.has(group.key)}
              <ChevronDown class="size-3.5 shrink-0 mt-0.5 text-muted-foreground" />
            {:else}
              <ChevronRight class="size-3.5 shrink-0 mt-0.5 text-muted-foreground" />
            {/if}
          {/if}
          <span class="min-w-0 space-y-0.5">
            <span class="flex items-center gap-1.5 flex-wrap">
              {#if rep.kind !== 'backend'}
                {#if rep.outcome === 'blocked'}
                  <Badge variant="destructive">Blocked</Badge>
                {:else if rep.outcome === 'allowed'}
                  <Badge variant="success">Allowed</Badge>
                {:else}
                  <Badge variant="secondary">Session</Badge>
                {/if}
              {/if}
              <Badge variant="outline" class="capitalize">{rep.kind}</Badge>
              {#if group.count > 1}
                <Badge variant="secondary">×{group.count}</Badge>
              {/if}
              <span class="font-mono font-medium truncate">{rep.target}</span>
            </span>
            <span class="block text-[11px] text-muted-foreground truncate">
              {new Date(rep.lastSeen).toLocaleTimeString()}
              {#if rep.reason}
                · {rep.reason}
              {/if}
              {#if rep.rule}
                · rule: <span class="font-mono">{rep.rule}</span>
              {/if}
            </span>
          </span>
        {/snippet}
        {#each visibleGroups as group (group.key)}
          {@const rep = group.representative}
          {@const multi = group.entries.length > 1}
          <div>
            <div class="flex items-center justify-between gap-3 px-3 py-2 text-xs">
              {#if multi}
                <button
                  type="button"
                  class="flex min-w-0 flex-1 items-start gap-1.5 text-left cursor-pointer"
                  aria-expanded={expanded.has(group.key)}
                  onclick={() => toggleExpanded(group.key)}
                >
                  {@render groupContent(group, rep, true)}
                </button>
              {:else}
                <div class="flex min-w-0 flex-1 items-start gap-1.5 text-left">
                  {@render groupContent(group, rep, false)}
                </div>
              {/if}

              {#if rep.kind === 'network' && (rep.outcome === 'blocked' || rep.outcome === 'allowed')}
                <Button
                  variant="outline"
                  size="sm"
                  disabled={inFlightTarget === rep.target}
                  onclick={() => applyRule(rep)}
                >
                  {#if rep.outcome === 'blocked'}
                    <Check class="size-3" />
                    Allow
                  {:else}
                    <Ban class="size-3" />
                    Block
                  {/if}
                </Button>
              {/if}

              {#if rep.kind === 'files' && rep.outcome === 'blocked'}
                <!-- Grant affordances for blocked file entries. A write-only grant
                     cannot fix a read denial, so read-blocked entries offer
                     "Allow read" / "Allow read and write" only. A readable path
                     needs only write permission added, so it keeps a plain
                     "Allow write" button. A hidden path offers "Allow write" /
                     "Allow read and write" — on macOS a write-only grant still
                     leaves reads denied by the denyRead mask. -->
                {#if rep.readBlocked === true}
                  <Menu
                    label="Allow"
                    items={READ_BLOCKED_GRANTS}
                    disabled={inFlightTarget === rep.target}
                    onselect={(grant) => allowPath(rep, grant)}
                  />
                {:else if hasReadAccess(profile, rep.target)}
                  <Button
                    variant="outline"
                    size="sm"
                    disabled={inFlightTarget === rep.target}
                    onclick={() => allowPath(rep, 'write')}
                  >
                    <Check class="size-3" />
                    Allow write
                  </Button>
                {:else}
                  <Menu
                    label="Allow"
                    items={HIDDEN_PATH_GRANTS}
                    disabled={inFlightTarget === rep.target}
                    onselect={(grant) => allowPath(rep, grant)}
                  />
                {/if}
              {/if}
            </div>

            {#if expanded.has(group.key) && multi}
              <div class="border-t border-border/60 bg-muted/40">
                {#each group.entries as entry (entry.id)}
                  <div class="flex items-center gap-2 py-1 pl-8 pr-3 text-[11px] text-muted-foreground">
                    <span class="font-mono">{new Date(entry.lastSeen).toLocaleTimeString()}</span>
                    {#if entry.count > 1}
                      <span class="font-medium">×{entry.count}</span>
                    {/if}
                  </div>
                {/each}
              </div>
            {/if}
          </div>
        {/each}
        {#if remainingCount > 0}
          <div class="px-3 py-2 flex items-center justify-between gap-2 text-[11px] text-muted-foreground bg-card/50">
            <span>Showing {visibleGroups.length} of {groups.length}</span>
            <Button
              variant="outline"
              size="sm"
              onclick={() => (visibleLimit += VISIBLE_STEP)}
            >
              Show more ({Math.min(VISIBLE_STEP, remainingCount)})
            </Button>
          </div>
        {/if}
      </div>
    {/if}
  </Card>
</div>
