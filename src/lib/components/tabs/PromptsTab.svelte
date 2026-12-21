<script lang="ts">
  import { RotateCcw, Trash2 } from '@lucide/svelte';
  import Badge from '$lib/components/ui/badge/Badge.svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import Switch from '$lib/components/ui/switch/Switch.svelte';
  import { profilesApi } from '$lib/api/profiles';
  import type { AppProfile } from '$lib/types/profile';
  import { entryPath } from '$lib/utils';

  interface Props {
    profile: AppProfile;
    isLinux: boolean;
    onUpdated: (profile: AppProfile) => void;
    onOpenFiles: () => void;
  }

  let { profile, isLinux, onUpdated, onOpenFiles }: Props = $props();

  let saving = $state(false);
  let saveError = $state<string | null>(null);

  const linuxFsPromptsBlocked = $derived.by(() => {
    if (!isLinux) return false;
    const c = profile.sandbox.capabilities;
    if (!c) return false;
    return c.display || c.audioPlayback || c.audioCapture || c.desktopPortals;
  });

  const hasRememberedDecisions = $derived(
    profile.prompts.alwaysAllowedNetwork.length > 0 ||
      profile.prompts.alwaysAllowedFilesystem.length > 0 ||
      profile.prompts.mutedNetwork.length > 0 ||
      profile.prompts.mutedFilesystem.length > 0,
  );

  function cloneProfile(): AppProfile {
    return JSON.parse(JSON.stringify(profile)) as AppProfile;
  }

  async function saveNext(next: AppProfile) {
    saving = true;
    saveError = null;
    try {
      const saved = await profilesApi.saveProfile(next);
      onUpdated(saved);
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    } finally {
      saving = false;
    }
  }

  async function toggleMaster(enabled: boolean) {
    const next = cloneProfile();
    next.prompts.enabled = enabled;
    await saveNext(next);
  }

  async function toggleNetworkPrompts(enabled: boolean) {
    const next = cloneProfile();
    next.prompts.network = enabled;
    await saveNext(next);
  }

  async function toggleFilesystemPrompts(enabled: boolean) {
    const next = cloneProfile();
    next.prompts.filesystem = enabled;
    await saveNext(next);
  }

  async function removeAlwaysAllowedNetwork(domain: string) {
    const next = cloneProfile();
    next.prompts.alwaysAllowedNetwork = next.prompts.alwaysAllowedNetwork.filter(
      (d) => d !== domain,
    );
    next.sandbox.network.allowedDomains = next.sandbox.network.allowedDomains.filter(
      (d) => d !== domain,
    );
    await saveNext(next);
  }

  async function removeAlwaysAllowedFs(path: string) {
    const next = cloneProfile();
    next.prompts.alwaysAllowedFilesystem = next.prompts.alwaysAllowedFilesystem.filter(
      (p) => p !== path,
    );
    next.sandbox.filesystem.allowWrite = next.sandbox.filesystem.allowWrite.filter(
      (p) => entryPath(p) !== path,
    );
    await saveNext(next);
  }

  async function removeMutedNetwork(domain: string) {
    const next = cloneProfile();
    next.prompts.mutedNetwork = next.prompts.mutedNetwork.filter((d) => d !== domain);
    await saveNext(next);
  }

  async function removeMutedFs(path: string) {
    const next = cloneProfile();
    next.prompts.mutedFilesystem = next.prompts.mutedFilesystem.filter((p) => p !== path);
    await saveNext(next);
  }

  async function resetAllRemembered() {
    const next = cloneProfile();
    const netToRemove = new Set(next.prompts.alwaysAllowedNetwork);
    const fsToRemove = new Set(next.prompts.alwaysAllowedFilesystem);

    next.sandbox.network.allowedDomains = next.sandbox.network.allowedDomains.filter(
      (d) => !netToRemove.has(d),
    );
    next.sandbox.filesystem.allowWrite = next.sandbox.filesystem.allowWrite.filter(
      (p) => !fsToRemove.has(entryPath(p)),
    );

    next.prompts.alwaysAllowedNetwork = [];
    next.prompts.alwaysAllowedFilesystem = [];
    next.prompts.mutedNetwork = [];
    next.prompts.mutedFilesystem = [];
    await saveNext(next);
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
      <h3 class="text-sm font-semibold">Ask When Blocked</h3>
      <p class="text-xs text-muted-foreground">
        Disabled by default so you are never interrupted unless you choose to be asked.
      </p>
    </div>

    <div class="divide-y divide-border rounded-md border border-border bg-muted/60">
      <div class="flex items-center justify-between gap-4 px-3 py-2.5">
        <div>
          <p class="text-xs font-medium">Ask me when blocked actions happen</p>
          <p class="text-[11px] text-muted-foreground">
            Show a prompt to allow once, for this session, always, or never ask again.
          </p>
        </div>
        <Switch
          aria-label="Ask me when blocked actions happen"
          checked={profile.prompts.enabled}
          disabled={saving}
          onchange={toggleMaster}
        />
      </div>

      <div class="flex items-center justify-between gap-4 px-3 py-2.5">
        <div>
          <p class="text-xs font-medium">Web & Network requests</p>
          <p class="text-[11px] text-muted-foreground">
            Prompt per website or host:port when blocked (applies live without restarting).
          </p>
        </div>
        <Switch
          aria-label="Web & Network prompts"
          checked={profile.prompts.network}
          disabled={saving || !profile.prompts.enabled}
          onchange={toggleNetworkPrompts}
        />
      </div>

      <div class="flex items-center justify-between gap-4 px-3 py-2.5">
        <div>
          <p class="text-xs font-medium">Files & Folders</p>
          {#if linuxFsPromptsBlocked}
            <p class="text-[11px] text-muted-foreground">
              Prompts cannot be shown on Linux while Display or Audio is enabled — blocked file
              access stays enforced, but the sandbox can only block, not ask. Allow folders you need
              under Files & folders.
            </p>
            <Button variant="outline" size="sm" class="mt-1.5" onclick={onOpenFiles}>Open Files & folders</Button>
          {:else}
            <p class="text-[11px] text-muted-foreground">
              Prompt per unique path when blocked (allowing requires restarting the app).
            </p>
          {/if}
        </div>
        <Switch
          aria-label="Files & Folders prompts"
          checked={!linuxFsPromptsBlocked && profile.prompts.filesystem}
          disabled={saving || !profile.prompts.enabled || linuxFsPromptsBlocked}
          onchange={toggleFilesystemPrompts}
        />
      </div>
    </div>
  </Card>

  <Card class="p-4 space-y-3">
    <div class="flex items-center justify-between gap-2">
      <div>
        <h3 class="text-sm font-semibold">Remembered Decisions</h3>
        <p class="text-xs text-muted-foreground">
          Rules you saved from interactive prompts — remove or reset them anytime.
        </p>
      </div>
      {#if hasRememberedDecisions}
        <Button variant="outline" size="sm" onclick={resetAllRemembered} disabled={saving}>
          <RotateCcw class="size-3.5" />
          Reset remembered choices
        </Button>
      {/if}
    </div>

    {#if !hasRememberedDecisions}
      <p class="text-xs text-muted-foreground">
        No remembered "Always allow" or "Never ask again" choices yet.
      </p>
    {:else}
      <div class="divide-y divide-border rounded-md border border-border bg-muted/60">
        {#each profile.prompts.alwaysAllowedNetwork as item (item)}
          <div class="flex items-center justify-between gap-2 px-3 py-2">
            <div class="flex items-center gap-2 min-w-0">
              <Badge variant="success">Always allow · Network</Badge>
              <span class="text-xs font-mono truncate">{item}</span>
            </div>
            <Button
              variant="ghost"
              size="icon"
              aria-label="Forget decision"
              onclick={() => removeAlwaysAllowedNetwork(item)}
              disabled={saving}
            >
              <Trash2 class="size-3.5 text-muted-foreground" />
            </Button>
          </div>
        {/each}

        {#each profile.prompts.alwaysAllowedFilesystem as item (item)}
          <div class="flex items-center justify-between gap-2 px-3 py-2">
            <div class="flex items-center gap-2 min-w-0">
              <Badge variant="success">Always allow · File</Badge>
              <span class="text-xs font-mono truncate">{item}</span>
            </div>
            <Button
              variant="ghost"
              size="icon"
              aria-label="Forget decision"
              onclick={() => removeAlwaysAllowedFs(item)}
              disabled={saving}
            >
              <Trash2 class="size-3.5 text-muted-foreground" />
            </Button>
          </div>
        {/each}

        {#each profile.prompts.mutedNetwork as item (item)}
          <div class="flex items-center justify-between gap-2 px-3 py-2">
            <div class="flex items-center gap-2 min-w-0">
              <Badge variant="secondary">Never ask · Network</Badge>
              <span class="text-xs font-mono truncate">{item}</span>
            </div>
            <Button
              variant="ghost"
              size="icon"
              aria-label="Unmute prompt"
              onclick={() => removeMutedNetwork(item)}
              disabled={saving}
            >
              <Trash2 class="size-3.5 text-muted-foreground" />
            </Button>
          </div>
        {/each}

        {#each profile.prompts.mutedFilesystem as item (item)}
          <div class="flex items-center justify-between gap-2 px-3 py-2">
            <div class="flex items-center gap-2 min-w-0">
              <Badge variant="secondary">Never ask · File</Badge>
              <span class="text-xs font-mono truncate">{item}</span>
            </div>
            <Button
              variant="ghost"
              size="icon"
              aria-label="Unmute prompt"
              onclick={() => removeMutedFs(item)}
              disabled={saving}
            >
              <Trash2 class="size-3.5 text-muted-foreground" />
            </Button>
          </div>
        {/each}
      </div>
    {/if}
  </Card>
</div>
