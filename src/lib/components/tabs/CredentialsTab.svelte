<script lang="ts">
  import { Plus, Trash2 } from '@lucide/svelte';
  import { untrack } from 'svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import Input from '$lib/components/ui/input/Input.svelte';
  import Switch from '$lib/components/ui/switch/Switch.svelte';
  import type {
    AppProfile,
    CredentialEnvVarConfig,
    CredentialFileConfig,
    CredentialsConfig,
  } from '$lib/types/profile';
  import { cloneProfile, persistProfile } from './profile-edit';

  interface Props {
    profile: AppProfile;
    onUpdated: (profile: AppProfile) => void;
  }

  let { profile, onUpdated }: Props = $props();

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

    saving = true;
    saveError = null;
    try {
      const next = cloneProfile(profile);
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
      onUpdated(await persistProfile(next));
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    } finally {
      saving = false;
    }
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