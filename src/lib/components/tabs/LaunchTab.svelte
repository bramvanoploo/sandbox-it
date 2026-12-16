<script lang="ts">
  import { FolderOpen, Save, Trash2 } from '@lucide/svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import Input from '$lib/components/ui/input/Input.svelte';
  import Switch from '$lib/components/ui/switch/Switch.svelte';
  import ParametersEditor from '$lib/components/ParametersEditor.svelte';
  import { discoveryApi } from '$lib/api/discovery';
  import { profilesApi } from '$lib/api/profiles';
  import type { AppProfile, AppType, CommandParameter } from '$lib/types/profile';

  interface Props {
    profile: AppProfile;
    onUpdated: (profile: AppProfile) => void;
    onDeleted: (id: string) => void;
  }

  let { profile, onUpdated, onDeleted }: Props = $props();

  let name = $state('');
  let command = $state('');
  let parameters = $state<CommandParameter[]>([]);
  let workingDir = $state('');
  let appType = $state<AppType>('gui');
  let chromiumProxyHint = $state(false);

  let saving = $state(false);
  let saveError = $state<string | null>(null);
  let confirmDelete = $state(false);
  let deleting = $state(false);

  $effect(() => {
    name = profile.name;
    command = profile.target.command;
    parameters = profile.target.parameters.map((p) => ({ ...p }));
    workingDir = profile.target.workingDir ?? '';
    appType = profile.appType;
    chromiumProxyHint = profile.target.chromiumProxyHint;
    confirmDelete = false;
    saveError = null;
  });

  async function browseCommand() {
    const picked = await discoveryApi.pickExecutableFile();
    if (picked) command = picked;
  }

  async function browseWorkingDir() {
    const picked = await discoveryApi.pickFolder('Select working folder');
    if (picked) workingDir = picked;
  }

  async function saveLaunchSettings() {
    if (!name.trim() || !command.trim()) {
      saveError = 'Application name and executable cannot be empty.';
      return;
    }
    saving = true;
    saveError = null;
    try {
      const next = JSON.parse(JSON.stringify(profile)) as AppProfile;
      next.name = name.trim();
      next.appType = appType;
      next.target.command = command.trim();
      next.target.parameters = parameters;
      next.target.workingDir = workingDir.trim() || null;
      next.target.chromiumProxyHint = chromiumProxyHint;

      const saved = await profilesApi.saveProfile(next);
      onUpdated(saved);
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    } finally {
      saving = false;
    }
  }

  async function handleDelete() {
    deleting = true;
    saveError = null;
    try {
      await profilesApi.deleteProfile(profile.id);
      onDeleted(profile.id);
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
      deleting = false;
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
    <div class="flex items-center justify-between gap-2">
      <div>
        <h3 class="text-sm font-semibold">Launch Configuration</h3>
        <p class="text-xs text-muted-foreground">
          Target executable, command-line parameters, and working folder.
        </p>
      </div>
      <Button size="sm" onclick={saveLaunchSettings} disabled={saving}>
        <Save class="size-3.5" />
        {saving ? 'Saving…' : 'Save Changes'}
      </Button>
    </div>

    <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
      <div class="space-y-1">
        <label for="launch-name" class="text-xs font-medium">Display Name</label>
        <Input id="launch-name" bind:value={name} />
      </div>

      <div class="space-y-1">
        <label for="launch-apptype" class="text-xs font-medium">Application Mode</label>
        <select
          id="launch-apptype"
          bind:value={appType}
          class="h-8 w-full rounded-md border border-input bg-card px-2.5 text-xs text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
        >
          <option value="gui">Desktop Application (GUI)</option>
          <option value="tui">Interactive Terminal (TUI)</option>
          <option value="cli">Command-Line / Service (CLI)</option>
        </select>
      </div>
    </div>

    <div class="space-y-1">
      <label for="launch-cmd" class="text-xs font-medium">Executable / Command</label>
      <div class="flex items-center gap-1.5">
        <Input id="launch-cmd" bind:value={command} class="font-mono" />
        <Button variant="outline" size="sm" onclick={browseCommand}>
          <FolderOpen class="size-3.5" />
          Browse…
        </Button>
      </div>
    </div>

    <div class="space-y-1">
      <label for="launch-workdir" class="text-xs font-medium">Working Folder</label>
      <div class="flex items-center gap-1.5">
        <Input id="launch-workdir" bind:value={workingDir} placeholder="~/Projects" class="font-mono" />
        <Button variant="outline" size="sm" onclick={browseWorkingDir}>
          <FolderOpen class="size-3.5" />
          Browse…
        </Button>
      </div>
    </div>

    <div class="space-y-1 pt-1">
      <span class="text-xs font-medium block">Parameters</span>
      <ParametersEditor bind:parameters />
    </div>

    <div class="flex items-center justify-between gap-4 border-t border-border pt-3">
      <div>
        <p class="text-xs font-medium">Chromium / Electron proxy flag hint</p>
        <p class="text-[11px] text-muted-foreground">
          Passes proxy flags automatically when website allowlists are active on Chromium-based apps.
        </p>
      </div>
      <Switch
        aria-label="Chromium proxy hint"
        bind:checked={chromiumProxyHint}
      />
    </div>
  </Card>

  <Card class="p-4 border-destructive/30 space-y-3">
    <div class="flex items-center justify-between gap-3">
      <div>
        <h3 class="text-sm font-semibold text-destructive">Remove Application</h3>
        <p class="text-xs text-muted-foreground">
          Deletes this Sandbox-It profile without uninstalling the underlying application.
        </p>
      </div>

      {#if !confirmDelete}
        <Button variant="destructive" size="sm" onclick={() => (confirmDelete = true)}>
          <Trash2 class="size-3.5" />
          Remove Application
        </Button>
      {:else}
        <div class="flex items-center gap-1.5 shrink-0">
          <Button
            variant="outline"
            size="sm"
            onclick={() => (confirmDelete = false)}
            disabled={deleting}
          >
            Cancel
          </Button>
          <Button variant="destructive" size="sm" onclick={handleDelete} disabled={deleting}>
            {deleting ? 'Removing…' : 'Remove Application'}
          </Button>
        </div>
      {/if}
    </div>
  </Card>
</div>
