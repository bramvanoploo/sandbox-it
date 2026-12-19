<script lang="ts">
  import { Pencil, Plus, RotateCw, Trash2 } from '@lucide/svelte';
  import Badge from '$lib/components/ui/badge/Badge.svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Input from '$lib/components/ui/input/Input.svelte';
  import Select from '$lib/components/ui/select/Select.svelte';
  import { inferenceApi, type ProbeResult } from '$lib/api/inference';
  import { KNOWN_INFERENCE_SERVERS } from '$lib/inference';
  import type { InferenceServerEntry } from '$lib/types/profile';

  interface Props {
    entries: InferenceServerEntry[];
    onChange: (next: InferenceServerEntry[]) => void;
  }

  let { entries, onChange }: Props = $props();

  interface Status {
    probing: boolean;
    result?: ProbeResult;
  }

  let statuses = $state<Record<string, Status>>({});
  let probeSeq = 0;

  // Re-probe on mount and whenever the entry list changes; stale probes are dropped.
  $effect(() => {
    const snapshot = entries.map((e) => ({ ...e }));
    const seq = ++probeSeq;
    const next: Record<string, Status> = {};
    for (const e of snapshot) next[entryKey(e)] = { probing: true };
    statuses = next;
    void (async () => {
      const results = await Promise.all(
        snapshot.map((e) => inferenceApi.probe(e.host, e.port).catch(() => ({ reachable: false }))),
      );
      if (seq !== probeSeq) return;
      snapshot.forEach((e, i) => {
        statuses[entryKey(e)] = { probing: false, result: results[i] };
      });
    })();
  });

  function entryKey(entry: InferenceServerEntry): string {
    return `${entry.serverId}:${entry.host}:${entry.port}`;
  }

  function labelFor(serverId: string): string {
    return (
      KNOWN_INFERENCE_SERVERS.find((s) => s.id === serverId)?.label ??
      (serverId === 'custom' ? 'Custom server' : serverId)
    );
  }

  // --- Add form ---
  let adding = $state(false);
  let formServerId = $state('ollama');
  let formHost = $state('localhost');
  let formPort = $state('11434');
  let formError = $state<string | null>(null);
  let formFallback = $state<{ hits: { port: number }[]; installed: boolean } | null>(null);
  let busy = $state(false);

  const serverOptions = [
    ...KNOWN_INFERENCE_SERVERS.map((s) => ({ value: s.id, label: s.label })),
    { value: 'custom', label: 'Custom server…' },
  ];

  function onServerChange(value: string) {
    formServerId = value;
    const known = KNOWN_INFERENCE_SERVERS.find((s) => s.id === value);
    formHost = known ? 'localhost' : '';
    formPort = known ? String(known.defaultPort) : '';
    formError = null;
    formFallback = null;
  }

  function resetForm() {
    adding = false;
    formError = null;
    formFallback = null;
    onServerChange(formServerId);
  }

  function validate(host: string, port: number): string | null {
    if (!/^[A-Za-z0-9.:-]+$/.test(host)) {
      return 'Use a hostname, IP, or domain — no URLs, spaces, or paths.';
    }
    // Mirrors the backend: a colon is only valid inside an IPv6 literal.
    if (host.includes(':') && !/^[0-9A-Fa-f:]+$/.test(host)) {
      return 'Host cannot include a port — put the port in the port field.';
    }
    if (!Number.isInteger(port) || port < 1 || port > 65535) {
      return 'Port must be a number between 1 and 65535.';
    }
    return null;
  }

  function isDuplicate(serverId: string, host: string, port: number, excludeKey?: string): boolean {
    return entries.some(
      (e) =>
        entryKey(e) !== excludeKey && e.serverId === serverId && e.host === host && e.port === port,
    );
  }

  function commitEntry(serverId: string, host: string, port: number) {
    onChange([...entries, { serverId, host, port }]);
    resetForm();
  }

  async function submitAdd(portOverride?: number) {
    const host = formHost.trim();
    const port = portOverride ?? Number(formPort);
    if (isDuplicate(formServerId, host, port)) {
      formError = 'This server is already configured.';
      return;
    }
    const error = validate(host, port);
    if (error) {
      formError = error;
      return;
    }
    busy = true;
    formError = null;
    formFallback = null;
    try {
      const result = await inferenceApi.probe(host, port);
      if (result.reachable) {
        commitEntry(formServerId, host, port);
        return;
      }
      const ports = [...new Set([...KNOWN_INFERENCE_SERVERS.map((s) => s.defaultPort), port])];
      const [scan, installed] = await Promise.all([
        inferenceApi.scan(host, ports).catch(() => []),
        formServerId === 'custom'
          ? Promise.resolve(false)
          : inferenceApi.installed(formServerId).catch(() => false),
      ]);
      formFallback = {
        hits: scan.filter((h) => h.reachable && h.port !== port),
        installed,
      };
    } finally {
      busy = false;
    }
  }

  // Save an unreachable target anyway (server not started yet, firewall, remote off).
  function addAnyway() {
    const host = formHost.trim();
    const port = Number(formPort);
    const error = validate(host, port);
    if (error) {
      formError = error;
      return;
    }
    if (isDuplicate(formServerId, host, port)) {
      formError = 'This server is already configured.';
      return;
    }
    commitEntry(formServerId, host, port);
  }

  async function retest(entry: InferenceServerEntry) {
    const key = entryKey(entry);
    statuses[key] = { probing: true };
    const result = await inferenceApi
      .probe(entry.host, entry.port)
      .catch(() => ({ reachable: false }));
    if (entries.some((e) => entryKey(e) === key)) {
      statuses[key] = { probing: false, result };
    }
  }

  // --- Edit ---
  let editingKey = $state<string | null>(null);
  let editHost = $state('');
  let editPort = $state('');

  function startEdit(entry: InferenceServerEntry) {
    editingKey = entryKey(entry);
    editHost = entry.host;
    editPort = String(entry.port);
    formError = null;
  }

  function saveEdit(key: string) {
    const host = editHost.trim();
    const port = Number(editPort);
    const error = validate(host, port);
    if (error) {
      formError = error;
      return;
    }
    const original = entries.find((e) => entryKey(e) === key);
    if (original && isDuplicate(original.serverId, host, port, key)) {
      formError = 'This server is already configured.';
      return;
    }
    onChange(entries.map((e) => (entryKey(e) === key ? { ...e, host, port } : e)));
    editingKey = null;
    formError = null;
  }

  function removeEntry(entry: InferenceServerEntry) {
    onChange(entries.filter((e) => entryKey(e) !== entryKey(entry)));
  }
</script>

<div class="space-y-2">
  <div class="flex items-center justify-between gap-2">
    <p class="text-xs font-medium">Inference servers</p>
    {#if !adding}
      <Button variant="outline" size="sm" onclick={() => (adding = true)}>
        <Plus class="size-3.5" />
        Add
      </Button>
    {/if}
  </div>

  {#if entries.length > 0}
    <div class="divide-y divide-border rounded-md border border-border bg-muted/60">
      {#each entries as entry (entryKey(entry))}
        {@const key = entryKey(entry)}
        {@const status = statuses[key]}
        <div class="flex items-center justify-between gap-2 px-3 py-1.5">
          {#if editingKey === key}
            <div class="flex flex-1 items-center gap-1.5">
              <Input bind:value={editHost} placeholder="Host" class="font-mono" />
              <Input bind:value={editPort} type="number" placeholder="Port" class="font-mono w-24" />
              <Button size="sm" variant="outline" onclick={() => saveEdit(key)}>Save</Button>
              <Button size="sm" variant="ghost" onclick={() => (editingKey = null)}>Cancel</Button>
            </div>
          {:else}
            <div class="flex min-w-0 items-center gap-2">
              <span class="text-xs font-medium truncate">{labelFor(entry.serverId)}</span>
              <span class="text-xs font-mono text-muted-foreground truncate">
                {entry.host}:{entry.port}
              </span>
              {#if status?.probing}
                <Badge variant="outline">Checking…</Badge>
              {:else if status?.result?.reachable}
                <Badge variant="success">
                  {status.result.detail ? `✓ ${status.result.detail}` : '✓ reachable'}
                </Badge>
              {:else if status}
                <Badge variant="destructive">✗ unreachable</Badge>
              {/if}
            </div>
            <div class="flex shrink-0 items-center gap-1">
              <Button
                variant="ghost"
                size="icon"
                aria-label="Re-test server"
                onclick={() => void retest(entry)}
              >
                <RotateCw class="size-3.5 text-muted-foreground" />
              </Button>
              <Button
                variant="ghost"
                size="icon"
                aria-label="Edit server"
                onclick={() => startEdit(entry)}
              >
                <Pencil class="size-3.5 text-muted-foreground" />
              </Button>
              <Button
                variant="ghost"
                size="icon"
                aria-label="Remove server"
                onclick={() => removeEntry(entry)}
              >
                <Trash2 class="size-3.5 text-muted-foreground" />
              </Button>
            </div>
          {/if}
        </div>
      {/each}
    </div>
  {/if}

  {#if adding}
    <form
      class="space-y-2 rounded-md border border-border p-3"
      onsubmit={(e) => {
        e.preventDefault();
        void submitAdd();
      }}
    >
      <div class="grid grid-cols-1 sm:grid-cols-3 gap-2">
        <Select options={serverOptions} bind:value={formServerId} onchange={onServerChange} />
        <Input bind:value={formHost} placeholder="Host (localhost, IP, or domain)" class="font-mono" />
        <Input bind:value={formPort} type="number" placeholder="Port" class="font-mono" />
      </div>
      <p class="text-[11px] text-muted-foreground">
        On WSL2, a server running on the Windows host needs that machine's IP unless mirrored
        networking is on.
      </p>
      {#if formError}
        <p class="text-xs text-destructive">{formError}</p>
      {/if}
      {#if formFallback}
        <div class="space-y-1 rounded-md border border-border bg-muted/50 px-3 py-2">
          <p class="text-xs text-muted-foreground">
            {labelFor(formServerId)} is not reachable at {formHost}:{formPort}.
          </p>
          {#each formFallback.hits as hit (hit.port)}
            <button
              type="button"
              class="block text-xs underline cursor-pointer text-muted-foreground hover:text-foreground"
              onclick={() => {
                formPort = String(hit.port);
                void submitAdd(hit.port);
              }}
            >
              Found {KNOWN_INFERENCE_SERVERS.find((s) => s.defaultPort === hit.port)?.label ?? 'a server'} on :{hit.port} — use it?
            </button>
          {/each}
          {#if formFallback.installed}
            <p class="text-xs text-muted-foreground">
              Installed on this machine, but the server isn't running — start it, then re-test from
              the list.
            </p>
          {/if}
          <div class="flex justify-end">
            <Button type="button" variant="outline" size="sm" onclick={addAnyway}>
              Add {formHost}:{formPort} anyway
            </Button>
          </div>
        </div>
      {/if}
      <div class="flex justify-end gap-1.5">
        <Button type="button" variant="ghost" size="sm" onclick={resetForm}>Cancel</Button>
        <Button type="submit" size="sm" disabled={busy}>
          {busy ? 'Testing…' : 'Add'}
        </Button>
      </div>
    </form>
  {/if}
</div>