<script lang="ts">
  import { Ban, Plus, Trash2 } from '@lucide/svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import Input from '$lib/components/ui/input/Input.svelte';
  import Switch from '$lib/components/ui/switch/Switch.svelte';
  import InferenceServersCard from '$lib/components/InferenceServersCard.svelte';
  import ModifiedField from '$lib/components/ModifiedField.svelte';
  import { untrack } from 'svelte';
  import type { AppProfile, InferenceServerEntry, SandboxRuntimeConfig } from '$lib/types/profile';
  import { LOCKED_INFERENCE_APP_IDS, rebuildInferenceDomains } from '$lib/inference';
  import { parsePortList } from '$lib/utils';
  import { diffSandbox, ownDirsOf } from '$lib/preset-diff';
  import type { SandboxFieldKey } from '$lib/preset-diff';
  import { cloneProfile, persistProfile, resetSandboxField } from './profile-edit';

  interface Props {
    profile: AppProfile;
    expertMode: boolean;
    isMacOS?: boolean;
    baseline: SandboxRuntimeConfig;
    onUpdated: (profile: AppProfile) => void;
  }

  let { profile, expertMode, isMacOS = false, baseline, onUpdated }: Props = $props();

  let newDomain = $state('');
  let newDeniedDomain = $state('');
  let allowedPortsInput = $state(
    untrack(() => profile.sandbox.network.allowedPorts?.join(', ') ?? ''),
  );
  let deniedPortsInput = $state(untrack(() => profile.sandbox.network.deniedPorts?.join(', ') ?? ''));
  let newUnixSocket = $state('');
  let newMachService = $state('');
  let saving = $state(false);
  let saveError = $state<string | null>(null);

  const changed = $derived(
    diffSandbox({
      sandbox: profile.sandbox,
      baseline,
      inference: profile.inferenceServers,
      ownDataDirs: ownDirsOf(profile),
    }),
  );

  async function resetAction(key: SandboxFieldKey) {
    saving = true;
    saveError = null;
    try {
      const updated = await resetSandboxField(profile, key, baseline);
      onUpdated(updated);
      if (key === 'net.allowedPorts') {
        allowedPortsInput = updated.sandbox.network.allowedPorts?.join(', ') ?? '';
      }
      if (key === 'net.deniedPorts') {
        deniedPortsInput = updated.sandbox.network.deniedPorts?.join(', ') ?? '';
      }
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    } finally {
      saving = false;
    }
  }

  async function resetActions(...keys: SandboxFieldKey[]) {
    for (const key of keys) await resetAction(key);
  }

  type NetworkMode = 'offline' | 'allowlist' | 'open';

  const lockedAgent = $derived(
    profile.appId != null && LOCKED_INFERENCE_APP_IDS.has(profile.appId),
  );

  const networkMode = $derived<NetworkMode>(
    profile.sandbox.network.disabled
      ? 'open'
      : profile.sandbox.network.allowedDomains.length > 0
        ? 'allowlist'
        : 'offline',
  );

  async function persist(mutated: AppProfile) {
    saving = true;
    saveError = null;
    try {
      onUpdated(await persistProfile(mutated, undefined, profile));
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    } finally {
      saving = false;
    }
  }

  async function setNetworkMode(mode: NetworkMode) {
    const next = cloneProfile(profile);
    if (mode === 'open') {
      next.sandbox.network.disabled = true;
      next.sandbox.network.allowedDomains = [];
    } else if (mode === 'offline') {
      delete next.sandbox.network.disabled;
      next.sandbox.network.allowedDomains = [];
    } else {
      delete next.sandbox.network.disabled;
    }
    await persist(next);
  }

  function domainRuleError(input: string): string | null {
    const domain = input
      .trim()
      .toLowerCase()
      .replace(/^https?:\/\//, '')
      .replace(/\/.*$/, '');
    const octet = '(?:25[0-5]|2[0-4]\\d|1\\d{2}|[1-9]?\\d)';
    const host = `(?:localhost|(?:${octet}\\.){3}${octet}|\\[[0-9a-f:]+\\]|(?:[a-z0-9](?:[a-z0-9-]*[a-z0-9])?\\.)+[a-z0-9](?:[a-z0-9-]*[a-z0-9])?)`;
    if (!new RegExp(`^(?:\\*\\.)?${host}(?::\\d{1,5})?$`).test(domain)) {
      return 'Invalid website rule: use a domain, *.example.com, host:port, or an IP — no URLs.';
    }
    return null;
  }

  async function addAllowedDomain() {
    const error = domainRuleError(newDomain);
    if (error) {
      saveError = error;
      return;
    }
    const domain = newDomain
      .trim()
      .toLowerCase()
      .replace(/^https?:\/\//, '')
      .replace(/\/.*$/, '');
    const next = cloneProfile(profile);
    delete next.sandbox.network.disabled;
    next.sandbox.network.deniedDomains = next.sandbox.network.deniedDomains.filter(
      (d) => d !== domain,
    );
    if (!next.sandbox.network.allowedDomains.includes(domain)) {
      next.sandbox.network.allowedDomains.push(domain);
    }
    newDomain = '';
    await persist(next);
  }

  async function removeAllowedDomain(domain: string) {
    const next = cloneProfile(profile);
    next.sandbox.network.allowedDomains = next.sandbox.network.allowedDomains.filter(
      (d) => d !== domain,
    );
    await persist(next);
  }

  async function addDeniedDomain() {
    const error = domainRuleError(newDeniedDomain);
    if (error) {
      saveError = error;
      return;
    }
    const domain = newDeniedDomain
      .trim()
      .toLowerCase()
      .replace(/^https?:\/\//, '')
      .replace(/\/.*$/, '');
    const next = cloneProfile(profile);
    if (!next.sandbox.network.deniedDomains.includes(domain)) {
      next.sandbox.network.deniedDomains.push(domain);
    }
    next.sandbox.network.allowedDomains = next.sandbox.network.allowedDomains.filter(
      (d) => d !== domain,
    );
    delete next.sandbox.network.disabled;
    newDeniedDomain = '';
    await persist(next);
  }

  async function removeDeniedDomain(domain: string) {
    const next = cloneProfile(profile);
    next.sandbox.network.deniedDomains = next.sandbox.network.deniedDomains.filter(
      (d) => d !== domain,
    );
    await persist(next);
  }

  const portsError = 'Ports must be numbers between 1 and 65535, comma-separated.';

  async function savePorts() {
    const allowed = parsePortList(allowedPortsInput);
    if (allowed === null) {
      saveError = portsError;
      return;
    }
    const denied = parsePortList(deniedPortsInput);
    if (denied === null) {
      saveError = portsError;
      return;
    }
    const next = cloneProfile(profile);
    if (allowed.length > 0) next.sandbox.network.allowedPorts = allowed;
    else delete next.sandbox.network.allowedPorts;
    if (denied.length > 0) next.sandbox.network.deniedPorts = denied;
    else delete next.sandbox.network.deniedPorts;
    await persist(next);
  }

  async function setNetworkFlag(
    key: 'allowLocalBinding' | 'allowAllUnixSockets' | 'allowUnauthenticatedHttpProxy',
    on: boolean,
  ) {
    const next = cloneProfile(profile);
    if (on) next.sandbox.network[key] = true;
    else delete next.sandbox.network[key];
    await persist(next);
  }

  async function addUnixSocket() {
    const path = newUnixSocket.trim();
    if (!path) return;
    const next = cloneProfile(profile);
    const list = next.sandbox.network.allowUnixSockets ?? [];
    if (!list.includes(path)) {
      list.push(path);
      next.sandbox.network.allowUnixSockets = list;
    }
    newUnixSocket = '';
    await persist(next);
  }

  async function removeUnixSocket(path: string) {
    const next = cloneProfile(profile);
    next.sandbox.network.allowUnixSockets = (next.sandbox.network.allowUnixSockets ?? []).filter(
      (p) => p !== path,
    );
    await persist(next);
  }

  function isValidMachService(name: string): boolean {
    if (!name || /\s/.test(name)) return false;
    const starIdx = name.indexOf('*');
    if (starIdx === -1) return /^[A-Za-z0-9._-]+$/.test(name);
    return starIdx === name.length - 1 && starIdx > 0 && /^[A-Za-z0-9._-]+$/.test(name.slice(0, -1));
  }

  async function addMachService() {
    const svc = newMachService.trim();
    if (!svc) return;
    if (!isValidMachService(svc)) {
      saveError =
        'Mach service names may contain letters, digits, dots, underscores, or hyphens, with at most one trailing "*".';
      return;
    }
    const next = cloneProfile(profile);
    const list = next.sandbox.network.allowMachLookup ?? [];
    if (!list.includes(svc)) {
      list.push(svc);
      next.sandbox.network.allowMachLookup = list;
    }
    newMachService = '';
    await persist(next);
  }

  async function removeMachService(svc: string) {
    const next = cloneProfile(profile);
    const list = (next.sandbox.network.allowMachLookup ?? []).filter((s) => s !== svc);
    if (list.length > 0) next.sandbox.network.allowMachLookup = list;
    else delete next.sandbox.network.allowMachLookup;
    await persist(next);
  }

  async function changeInferenceServers(next: InferenceServerEntry[]) {
    const mutated = cloneProfile(profile);
    mutated.sandbox.network.allowedDomains = rebuildInferenceDomains(
      profile.sandbox.network.allowedDomains,
      profile.inferenceServers ?? [],
      next,
    );
    if (next.length) mutated.inferenceServers = next;
    else delete mutated.inferenceServers;
    await persist(mutated);
  }
</script>

<div class="space-y-4">
  {#if saveError}
    <div
      class="rounded-md border border-destructive/30 bg-destructive/10 p-2.5 text-xs text-destructive"
    >
      {saveError}
    </div>
  {/if}

  {#if profile.category === 'ai-agent' && !lockedAgent}
    <Card class="p-4 space-y-3">
      <div>
        <h3 class="text-sm font-semibold">Inference servers</h3>
        <p class="text-xs text-muted-foreground">
          Local model servers this agent may reach. Rules are written to Allowed Websites below.
        </p>
      </div>
      <InferenceServersCard
        entries={profile.inferenceServers ?? []}
        onChange={(next) => void changeInferenceServers(next)}
      />
    </Card>
  {/if}

  <Card class="p-4 space-y-3">
    <div>
      <h3 class="text-sm font-semibold">Network</h3>
      <p class="text-xs text-muted-foreground">
        Control whether this app can access the internet or only specific websites.
      </p>
    </div>

    <div class="flex items-center gap-2">
      <div class="inline-flex rounded-md border border-border bg-muted/60 p-0.5">
        {#each [
          { id: 'offline' as const, label: 'Offline' },
          { id: 'allowlist' as const, label: 'Allowed Websites' },
          { id: 'open' as const, label: 'Open Internet' },
        ] as opt (opt.id)}
          <button
            type="button"
            disabled={saving}
            onclick={() => setNetworkMode(opt.id)}
            class="rounded px-3 py-1.5 text-xs font-medium transition-colors cursor-pointer {networkMode ===
            opt.id
              ? 'bg-card text-foreground shadow-xs'
              : 'text-muted-foreground hover:text-foreground'}"
          >
            {opt.label}
          </button>
        {/each}
      </div>
      {#if changed.has('net.disabled') || changed.has('net.allowed')}
        <ModifiedField
          onReset={() => resetActions('net.disabled', 'net.allowed')}
          disabled={saving}
        />
      {/if}
    </div>

    {#if networkMode === 'allowlist' || !profile.sandbox.network.disabled}
      <div class="space-y-2 pt-1">
        <form
          class="flex items-center gap-1.5"
          onsubmit={(e) => {
            e.preventDefault();
            void addAllowedDomain();
          }}
        >
          <Input
            bind:value={newDomain}
            placeholder="Add domain or host:port (e.g. api.openai.com:443, *.npmjs.org)"
            class="font-mono"
          />
          <Button type="submit" variant="outline" size="sm" disabled={saving || !newDomain.trim()}>
            <Plus class="size-3.5" />
            Allow
          </Button>
        </form>

        {#if changed.has('net.allowed')}
          <div class="flex justify-end">
            <ModifiedField onReset={() => resetAction('net.allowed')} disabled={saving} />
          </div>
        {/if}

        {#if profile.sandbox.network.allowedDomains.length > 0}
          <div class="divide-y divide-border rounded-md border border-border bg-muted/60">
            {#each profile.sandbox.network.allowedDomains as domain (domain)}
              <div class="flex items-center justify-between gap-2 px-3 py-1.5">
                <span class="text-xs font-mono truncate">{domain}</span>
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label="Remove domain"
                  onclick={() => removeAllowedDomain(domain)}
                  disabled={saving}
                >
                  <Trash2 class="size-3.5 text-muted-foreground" />
                </Button>
              </div>
            {/each}
          </div>
        {/if}

        <div class="space-y-2 pt-2">
          <div class="flex items-center justify-between gap-2">
            <p class="text-xs font-medium">Blocked Websites</p>
            {#if changed.has('net.denied')}
              <ModifiedField onReset={() => resetAction('net.denied')} disabled={saving} />
            {/if}
          </div>
          <form
            class="flex items-center gap-1.5"
            onsubmit={(e) => {
              e.preventDefault();
              void addDeniedDomain();
            }}
          >
            <Input
              bind:value={newDeniedDomain}
              placeholder="Block domain or host:port (overrides allowed)"
              class="font-mono"
            />
            <Button
              type="submit"
              variant="outline"
              size="sm"
              disabled={saving || !newDeniedDomain.trim()}
            >
              <Ban class="size-3.5" />
              Block
            </Button>
          </form>

          {#if profile.sandbox.network.deniedDomains.length > 0}
            <div class="divide-y divide-border rounded-md border border-border bg-muted/60">
              {#each profile.sandbox.network.deniedDomains as domain (domain)}
                <div class="flex items-center justify-between gap-2 px-3 py-1.5">
                  <span class="text-xs font-mono truncate">{domain}</span>
                  <Button
                    variant="ghost"
                    size="icon"
                    aria-label="Remove blocked domain"
                    onclick={() => removeDeniedDomain(domain)}
                    disabled={saving}
                  >
                    <Trash2 class="size-3.5 text-muted-foreground" />
                  </Button>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      </div>
    {:else}
      <p class="text-xs text-muted-foreground">
        Outbound internet is unrestricted while files, credentials, and hardware remain sandboxed.
      </p>
    {/if}

    <details class="pt-1">
      <summary class="text-xs text-muted-foreground hover:text-foreground cursor-pointer">
        Specific ports
      </summary>
      <div class="space-y-2 pt-2">
        <div class="space-y-1">
          <p class="text-xs font-medium">Allowed ports</p>
          <div class="flex items-center gap-1.5">
            <Input bind:value={allowedPortsInput} placeholder="e.g. 443, 8080" class="font-mono" />
          </div>
        </div>
        <div class="space-y-1">
          <p class="text-xs font-medium">Blocked ports</p>
          <div class="flex items-center gap-1.5">
            <Input bind:value={deniedPortsInput} placeholder="e.g. 22, 3389" class="font-mono" />
          </div>
        </div>
        <div class="flex items-center gap-2">
          {#if changed.has('net.allowedPorts') || changed.has('net.deniedPorts')}
            <ModifiedField
              onReset={() => resetActions('net.allowedPorts', 'net.deniedPorts')}
              disabled={saving}
            />
          {/if}
          <Button size="sm" onclick={savePorts} disabled={saving}>Save ports</Button>
        </div>
      </div>
    </details>
  </Card>

  {#if expertMode}
    <Card class="p-4 space-y-3">
      <div>
        <h3 class="text-sm font-semibold">Expert network controls</h3>
        <p class="text-xs text-muted-foreground">Advanced switches that change the sandbox rules.</p>
      </div>

      <div class="flex items-center justify-between gap-4 rounded-md border border-border bg-muted/60 px-3 py-2.5">
        <div class="min-w-0">
          <p class="text-xs font-medium">Allow apps to listen on local ports</p>
          <p class="text-[11px] text-muted-foreground">
            The app can run a server other machines on your network can reach.
          </p>
        </div>
        <div class="flex items-center gap-2 shrink-0">
          {#if changed.has('net.allowLocalBinding')}
            <ModifiedField onReset={() => resetAction('net.allowLocalBinding')} disabled={saving} />
          {/if}
          <Switch
            aria-label="Allow apps to listen on local ports"
            checked={profile.sandbox.network.allowLocalBinding ?? false}
            disabled={saving}
            onchange={(on) => setNetworkFlag('allowLocalBinding', on)}
          />
        </div>
      </div>

      <div class="flex items-center justify-between gap-4 rounded-md border border-border bg-muted/60 px-3 py-2.5">
        <div class="min-w-0">
          <p class="text-xs font-medium">Allow unauthenticated proxy</p>
          <p class="text-[11px] text-destructive">
            The app can send traffic through a proxy that checks no credentials.
          </p>
        </div>
        <div class="flex items-center gap-2 shrink-0">
          {#if changed.has('net.allowUnauthenticatedHttpProxy')}
            <ModifiedField
              onReset={() => resetAction('net.allowUnauthenticatedHttpProxy')}
              disabled={saving}
            />
          {/if}
          <Switch
            aria-label="Allow unauthenticated proxy"
            checked={profile.sandbox.network.allowUnauthenticatedHttpProxy ?? false}
            disabled={saving}
            onchange={(on) => setNetworkFlag('allowUnauthenticatedHttpProxy', on)}
          />
        </div>
      </div>

      <div class="flex items-center justify-between gap-4 rounded-md border border-border bg-muted/60 px-3 py-2.5">
        <div class="min-w-0">
          <p class="text-xs font-medium">All unix sockets</p>
          <p class="text-[11px] text-destructive">
            The app can reach every socket — including Docker and D-Bus. This breaks isolation.
          </p>
        </div>
        <div class="flex items-center gap-2 shrink-0">
          {#if changed.has('net.allowAllUnixSockets')}
            <ModifiedField onReset={() => resetAction('net.allowAllUnixSockets')} disabled={saving} />
          {/if}
          <Switch
            aria-label="All unix sockets"
            checked={profile.sandbox.network.allowAllUnixSockets ?? false}
            disabled={saving}
            onchange={(on) => setNetworkFlag('allowAllUnixSockets', on)}
          />
        </div>
      </div>

      <div class="space-y-2">
        <div class="flex items-center justify-between gap-2">
          <p class="text-xs font-medium">Specific unix sockets</p>
          {#if changed.has('net.allowUnixSockets')}
            <ModifiedField onReset={() => resetAction('net.allowUnixSockets')} disabled={saving} />
          {/if}
        </div>
        <form
          class="flex items-center gap-1.5"
          onsubmit={(e) => {
            e.preventDefault();
            void addUnixSocket();
          }}
        >
          <Input
            bind:value={newUnixSocket}
            placeholder={isMacOS ? '/tmp/app.sock' : '/run/user/1000/keyring/ssh'}
            class="font-mono"
          />
          <Button type="submit" variant="outline" size="sm" disabled={saving || !newUnixSocket.trim()}>
            <Plus class="size-3.5" />
            Allow
          </Button>
        </form>
        {#if (profile.sandbox.network.allowUnixSockets?.length ?? 0) > 0}
          <div class="divide-y divide-border rounded-md border border-border bg-muted/60">
            {#each profile.sandbox.network.allowUnixSockets ?? [] as path (path)}
              <div class="flex items-center justify-between gap-2 px-3 py-1.5">
                <span class="text-xs font-mono truncate">{path}</span>
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label="Remove unix socket"
                  onclick={() => removeUnixSocket(path)}
                  disabled={saving}
                >
                  <Trash2 class="size-3.5 text-muted-foreground" />
                </Button>
              </div>
            {/each}
          </div>
        {/if}
      </div>

      {#if isMacOS}
        <div class="space-y-2 border-t border-border pt-3">
          <div class="flex items-center justify-between gap-2">
            <p class="text-xs font-medium">Mach / XPC services (macOS)</p>
            {#if changed.has('net.allowMachLookup')}
              <ModifiedField onReset={() => resetAction('net.allowMachLookup')} disabled={saving} />
            {/if}
          </div>
          <form
            class="flex items-center gap-1.5"
            onsubmit={(e) => {
              e.preventDefault();
              void addMachService();
            }}
          >
            <Input
              bind:value={newMachService}
              placeholder="com.apple.example or com.vendor.*"
              class="font-mono"
            />
            <Button
              type="submit"
              variant="outline"
              size="sm"
              disabled={saving || !newMachService.trim()}
            >
              <Plus class="size-3.5" />
              Allow
            </Button>
          </form>
          {#if (profile.sandbox.network.allowMachLookup?.length ?? 0) > 0}
            <div class="divide-y divide-border rounded-md border border-border bg-muted/60">
              {#each profile.sandbox.network.allowMachLookup ?? [] as svc (svc)}
                <div class="flex items-center justify-between gap-2 px-3 py-1.5">
                  <span class="text-xs font-mono truncate">{svc}</span>
                  <Button
                    variant="ghost"
                    size="icon"
                    aria-label="Remove Mach service"
                    onclick={() => removeMachService(svc)}
                    disabled={saving}
                  >
                    <Trash2 class="size-3.5 text-muted-foreground" />
                  </Button>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      {/if}
    </Card>
  {/if}
</div>