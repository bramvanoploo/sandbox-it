<script lang="ts">
  import { untrack } from 'svelte';
  import { Ban, ChevronDown, ChevronRight, FolderPlus, Plus, Trash2 } from '@lucide/svelte';
  import Badge from '$lib/components/ui/badge/Badge.svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import Input from '$lib/components/ui/input/Input.svelte';
  import Switch from '$lib/components/ui/switch/Switch.svelte';
  import { discoveryApi } from '$lib/api/discovery';
  import { profilesApi } from '$lib/api/profiles';
  import type {
    AppProfile,
    CapabilitiesConfig,
    CredentialEnvVarConfig,
    CredentialFileConfig,
    CredentialsConfig,
    FilesystemPathEntry,
  } from '$lib/types/profile';
  import { entryPath } from '$lib/utils';

  interface Props {
    profile: AppProfile;
    onUpdated: (profile: AppProfile) => void;
  }

  let { profile, onUpdated }: Props = $props();

  let newDomain = $state('');
  let newDeniedDomain = $state('');
  let showProtectedPaths = $state(false);
  let saving = $state(false);
  let saveError = $state<string | null>(null);

  let credentialFiles = $state<CredentialFileConfig[]>(
    untrack(() => (profile.sandbox.credentials?.files ?? []).map((file) => ({ ...file }))),
  );
  let credentialEnvVars = $state<CredentialEnvVarConfig[]>(
    untrack(() => (profile.sandbox.credentials?.envVars ?? []).map((envVar) => ({ ...envVar }))),
  );
  let allowPlaintextInject = $state(
    untrack(() => profile.sandbox.credentials?.allowPlaintextInject ?? false),
  );

  type NetworkMode = 'offline' | 'allowlist' | 'open';

  const networkMode = $derived<NetworkMode>(
    profile.sandbox.network.disabled
      ? 'open'
      : profile.sandbox.network.allowedDomains.length > 0
        ? 'allowlist'
        : 'offline',
  );

  const capabilitiesMeta: Array<{
    key: keyof CapabilitiesConfig;
    label: string;
    subtitle: string;
  }> = [
    {
      key: 'display',
      label: 'Display & Windows',
      subtitle: 'Show graphical windows on Wayland or X11.',
    },
    {
      key: 'gpu',
      label: 'GPU Acceleration',
      subtitle: 'Allow hardware graphics rendering (/dev/dri or Metal).',
    },
    {
      key: 'audioPlayback',
      label: 'Audio Output (Speakers)',
      subtitle: 'Play sound through your speakers or headphones.',
    },
    {
      key: 'audioCapture',
      label: 'Microphone (Audio Input)',
      subtitle: 'Record audio from microphones and audio interfaces.',
    },
    {
      key: 'videoCapture',
      label: 'Camera (Video Input)',
      subtitle: 'Access connected webcams (/dev/video*).',
    },
    {
      key: 'desktopPortals',
      label: 'Desktop Portals & File Pickers',
      subtitle: 'Let the app open native file dialogs and links via D-Bus.',
    },
    {
      key: 'clipboard',
      label: 'Clipboard',
      subtitle: 'Copy and paste between this app and the desktop.',
    },
    {
      key: 'pty',
      label: 'Terminal (PTY)',
      subtitle: 'Allow interactive terminal prompts and text-UI rendering.',
    },
  ];

  function cloneProfile(): AppProfile {
    return JSON.parse(JSON.stringify(profile)) as AppProfile;
  }

  async function persist(mutated: AppProfile) {
    mutated.customized = true;
    saving = true;
    saveError = null;
    try {
      const saved = await profilesApi.saveProfile(mutated);
      onUpdated(saved);
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    } finally {
      saving = false;
    }
  }

  async function addWritableFolder() {
    const picked = await discoveryApi.pickFolder('Allow app to read & write folder');
    if (!picked) return;
    const next = cloneProfile();
    if (!next.sandbox.filesystem.allowWrite.includes(picked)) {
      next.sandbox.filesystem.allowWrite.push(picked);
      await persist(next);
    }
  }

  async function removeWritableFolder(folder: FilesystemPathEntry) {
    const next = cloneProfile();
    next.sandbox.filesystem.allowWrite = next.sandbox.filesystem.allowWrite.filter(
      (item) => entryPath(item) !== entryPath(folder),
    );
    await persist(next);
  }

  async function setNetworkMode(mode: NetworkMode) {
    const next = cloneProfile();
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
    const next = cloneProfile();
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
    const next = cloneProfile();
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
    const next = cloneProfile();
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
    const next = cloneProfile();
    next.sandbox.network.deniedDomains = next.sandbox.network.deniedDomains.filter(
      (d) => d !== domain,
    );
    await persist(next);
  }

  async function toggleCapability(key: keyof CapabilitiesConfig, checked: boolean) {
    const next = cloneProfile();
    const caps: CapabilitiesConfig = next.sandbox.capabilities ?? {
      display: false,
      gpu: false,
      audioPlayback: false,
      audioCapture: false,
      videoCapture: false,
      desktopPortals: false,
      clipboard: false,
      pty: false,
    };
    caps[key] = checked;
    next.sandbox.capabilities = caps;
    await persist(next);
  }

  async function saveCredentials() {
    const files: CredentialFileConfig[] = credentialFiles
      .map((file) => ({ path: file.path.trim(), mode: file.mode }))
      .filter((file) => file.path.length > 0);
    const envVars: CredentialEnvVarConfig[] = credentialEnvVars
      .map((envVar) => ({ name: envVar.name.trim(), mode: envVar.mode }))
      .filter((envVar) => envVar.name.length > 0);

    if (!allowPlaintextInject && [...files, ...envVars].some((entry) => entry.mode === 'mask')) {
      saveError =
        'Masked credentials require plaintext injection (this build has no TLS termination).';
      return;
    }

    const next = cloneProfile();
    if (files.length === 0 && envVars.length === 0 && !allowPlaintextInject) {
      delete next.sandbox.credentials;
    } else {
      // Keep unmodeled keys (awsPairs, sigv4, per-entry extract…) the GUI doesn't edit.
      const credentials: CredentialsConfig = { ...(profile.sandbox.credentials ?? {}) };
      if (files.length > 0) credentials.files = files;
      else delete credentials.files;
      if (envVars.length > 0) credentials.envVars = envVars;
      else delete credentials.envVars;
      if (allowPlaintextInject) credentials.allowPlaintextInject = true;
      else delete credentials.allowPlaintextInject;
      next.sandbox.credentials = credentials;
    }
    await persist(next);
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

  <!-- Files & Folders -->
  <Card class="p-4 space-y-3">
    <div class="flex items-center justify-between gap-2">
      <div>
        <h3 class="text-sm font-semibold">Files & Folders</h3>
        <p class="text-xs text-muted-foreground">
          Folders this app is allowed to modify. Everything else stays read-only or hidden.
        </p>
      </div>
      <Button variant="outline" size="sm" onclick={addWritableFolder} disabled={saving}>
        <FolderPlus class="size-3.5" />
        Add Folder
      </Button>
    </div>

    {#if profile.sandbox.filesystem.allowWrite.length === 0}
      <p class="text-xs text-muted-foreground">No writable folders configured (strict read-only).</p>
    {:else}
      <div class="divide-y divide-border rounded-md border border-border bg-muted/60">
        {#each profile.sandbox.filesystem.allowWrite as folder (folder)}
          <div class="flex items-center justify-between gap-2 px-3 py-2">
            <div class="flex items-center gap-2 min-w-0">
              <Badge variant="outline">Read / Write</Badge>
              <span class="text-xs font-mono truncate">{folder}</span>
            </div>
            <Button
              variant="ghost"
              size="icon"
              aria-label="Remove folder"
              onclick={() => removeWritableFolder(folder)}
              disabled={saving}
            >
              <Trash2 class="size-3.5 text-muted-foreground" />
            </Button>
          </div>
        {/each}
      </div>
    {/if}

    <div class="pt-1">
      <button
        type="button"
        class="inline-flex items-center gap-1 text-xs text-muted-foreground hover:text-foreground cursor-pointer"
        onclick={() => (showProtectedPaths = !showProtectedPaths)}
      >
        {#if showProtectedPaths}
          <ChevronDown class="size-3.5" />
        {:else}
          <ChevronRight class="size-3.5" />
        {/if}
        Protected sensitive locations ({profile.sandbox.filesystem.denyRead.length} hidden)
      </button>

      {#if showProtectedPaths}
        <div class="mt-2 flex flex-wrap gap-1.5">
          {#each profile.sandbox.filesystem.denyRead as hiddenPath (hiddenPath)}
            <Badge variant="secondary" class="font-mono">{hiddenPath}</Badge>
          {/each}
        </div>
      {/if}
    </div>
  </Card>

  <!-- Network -->
  <Card class="p-4 space-y-3">
    <div>
      <h3 class="text-sm font-semibold">Network</h3>
      <p class="text-xs text-muted-foreground">
        Control whether this app can access the internet or only specific websites.
      </p>
    </div>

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
          <p class="text-xs font-medium">Blocked Websites</p>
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
            <Button type="submit" variant="outline" size="sm" disabled={saving || !newDeniedDomain.trim()}>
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
  </Card>

  <!-- Hardware & Desktop -->
  <Card class="p-4 space-y-3">
    <div>
      <h3 class="text-sm font-semibold">Hardware & Desktop</h3>
      <p class="text-xs text-muted-foreground">
        Device and desktop capabilities granted to this application.
      </p>
    </div>

    <div class="divide-y divide-border rounded-md border border-border bg-muted/60">
      {#each capabilitiesMeta as item (item.key)}
        {@const checked = profile.sandbox.capabilities?.[item.key] ?? false}
        <div class="flex items-center justify-between gap-4 px-3 py-2.5">
          <div class="min-w-0">
            <p class="text-xs font-medium">{item.label}</p>
            <p class="text-[11px] text-muted-foreground">{item.subtitle}</p>
          </div>
          <Switch
            aria-label={item.label}
            {checked}
            disabled={saving}
            onchange={(nextVal) => toggleCapability(item.key, nextVal)}
          />
        </div>
      {/each}
    </div>
  </Card>

  <!-- Credentials -->
  <Card class="p-4 space-y-3">
    <div>
      <h3 class="text-sm font-semibold">Credentials</h3>
      <p class="text-xs text-muted-foreground">
        Hide secrets from the sandboxed app. "Deny" blocks reads entirely; "Mask" substitutes fake
        sentinels so the app only sees placeholders.
      </p>
    </div>

    <div class="space-y-2">
      <p class="text-xs font-medium">Credential Files</p>
      {#if credentialFiles.length === 0}
        <p class="text-xs text-muted-foreground">No protected credential files.</p>
      {/if}
      <div class="space-y-1.5">
        {#each credentialFiles as file, index (index)}
          <div class="flex items-center gap-1.5">
            <Input bind:value={file.path} placeholder="~/.aws/credentials" class="font-mono" />
            <select
              bind:value={file.mode}
              disabled={saving}
              class="h-8 shrink-0 rounded-md border border-input bg-background px-2 py-1 text-xs text-foreground transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50 cursor-pointer"
            >
              <option value="deny">Deny</option>
              <option value="mask">Mask</option>
            </select>
            <Button
              variant="ghost"
              size="icon"
              aria-label="Remove credential file"
              onclick={() => credentialFiles.splice(index, 1)}
              disabled={saving}
            >
              <Trash2 class="size-3.5 text-muted-foreground" />
            </Button>
          </div>
        {/each}
      </div>
      <Button
        variant="outline"
        size="sm"
        onclick={() => credentialFiles.push({ path: '', mode: 'deny' })}
        disabled={saving}
      >
        <Plus class="size-3.5" />
        Add file
      </Button>
    </div>

    <div class="space-y-2">
      <p class="text-xs font-medium">Environment Variables</p>
      {#if credentialEnvVars.length === 0}
        <p class="text-xs text-muted-foreground">No protected environment variables.</p>
      {/if}
      <div class="space-y-1.5">
        {#each credentialEnvVars as envVar, index (index)}
          <div class="flex items-center gap-1.5">
            <Input bind:value={envVar.name} placeholder="OPENAI_API_KEY" class="font-mono" />
            <select
              bind:value={envVar.mode}
              disabled={saving}
              class="h-8 shrink-0 rounded-md border border-input bg-background px-2 py-1 text-xs text-foreground transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50 cursor-pointer"
            >
              <option value="deny">Deny</option>
              <option value="mask">Mask</option>
            </select>
            <Button
              variant="ghost"
              size="icon"
              aria-label="Remove credential environment variable"
              onclick={() => credentialEnvVars.splice(index, 1)}
              disabled={saving}
            >
              <Trash2 class="size-3.5 text-muted-foreground" />
            </Button>
          </div>
        {/each}
      </div>
      <Button
        variant="outline"
        size="sm"
        onclick={() => credentialEnvVars.push({ name: '', mode: 'deny' })}
        disabled={saving}
      >
        <Plus class="size-3.5" />
        Add variable
      </Button>
    </div>

    <div class="flex items-center justify-between gap-4 rounded-md border border-border bg-muted/60 px-3 py-2.5">
      <div class="min-w-0">
        <p class="text-xs font-medium">Plaintext injection</p>
        <p class="text-[11px] text-muted-foreground">
          Hand real secret values to the app instead of placeholders. Required for masking.
        </p>
      </div>
      <Switch
        aria-label="Plaintext injection"
        bind:checked={allowPlaintextInject}
        disabled={saving}
      />
    </div>

    <div class="flex justify-end">
      <Button size="sm" onclick={saveCredentials} disabled={saving}>Save credentials</Button>
    </div>
  </Card>
</div>
