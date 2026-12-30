<script lang="ts">
  import { FolderOpen, Save, Trash2 } from '@lucide/svelte';
  import Badge from '$lib/components/ui/badge/Badge.svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import Input from '$lib/components/ui/input/Input.svelte';
  import Select from '$lib/components/ui/select/Select.svelte';
  import Switch from '$lib/components/ui/switch/Switch.svelte';
  import ParametersEditor from '$lib/components/ParametersEditor.svelte';
  import { discoveryApi } from '$lib/api/discovery';
  import { profilesApi } from '$lib/api/profiles';
  import { sessionsApi } from '$lib/api/sessions';
  import type { AppProfile, AppType, BackendDecl, CommandParameter } from '$lib/types/profile';
  import { cloneProfile, persistProfile, saveBackends, splitCommandArgs } from './profile-edit';

  interface Props {
    profile: AppProfile;
    isMacOS?: boolean;
    onUpdated: (profile: AppProfile) => void;
    onDeleted: (id: string) => void;
  }

  let { profile, isMacOS = false, onUpdated, onDeleted }: Props = $props();

  let name = $state('');
  let command = $state('');
  let parameters = $state<CommandParameter[]>([]);
  let workingDir = $state('');
  let appType = $state<AppType>('gui');
  let chromiumProxyHint = $state(false);
  let useHostAppData = $state(false);

  let newBackendName = $state('');
  let newBackendCommand = $state('');
  let backendsBusy = $state(false);
  let backendsError = $state<string | null>(null);

  let saving = $state(false);
  let togglingLauncher = $state(false);
  let saveError = $state<string | null>(null);
  let confirmDelete = $state(false);
  let deleting = $state(false);

  const backends = $derived(profile.backends ?? []);
  let lastLaunchKey = '';
  let lastProfileId = '';

  $effect(() => {
    const launchKey = JSON.stringify([
      profile.id,
      profile.name,
      profile.target.command,
      profile.target.parameters,
      profile.target.workingDir ?? '',
      profile.appType,
      profile.target.chromiumProxyHint,
      profile.useHostAppData ?? false,
    ]);
    if (launchKey !== lastLaunchKey) {
      lastLaunchKey = launchKey;
      name = profile.name;
      command = profile.target.command;
      parameters = profile.target.parameters.map((p) => ({ ...p }));
      workingDir = profile.target.workingDir ?? '';
      appType = profile.appType;
      chromiumProxyHint = profile.target.chromiumProxyHint;
      useHostAppData = profile.useHostAppData ?? false;
      saveError = null;
    }
  });

  $effect(() => {
    if (profile.id !== lastProfileId) {
      lastProfileId = profile.id;
      confirmDelete = false;
      newBackendName = '';
      newBackendCommand = '';
      backendsError = null;
    }
  });

  async function browseCommand() {
    const picked = await discoveryApi.pickExecutableFile();
    if (picked) command = picked;
  }

  async function browseWorkingDir() {
    const picked = await discoveryApi.pickFolder('Select working folder');
    if (picked) workingDir = picked;
  }

  async function toggleDesktopLauncher(installed: boolean) {
    togglingLauncher = true;
    saveError = null;
    try {
      const updated = installed
        ? await sessionsApi.installLauncher(profile.id)
        : await sessionsApi.removeLauncher(profile.id);
      onUpdated(updated);
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    } finally {
      togglingLauncher = false;
    }
  }

  async function saveLaunchSettings() {
    if (!name.trim() || !command.trim()) {
      saveError = 'Application name and executable cannot be empty.';
      return;
    }
    saving = true;
    saveError = null;
    try {
      const next = cloneProfile(profile);
      next.name = name.trim();
      next.appType = appType;
      next.target.command = command.trim();
      next.target.parameters = parameters;
      next.target.workingDir = workingDir.trim() || null;
      next.target.chromiumProxyHint = chromiumProxyHint;
      next.useHostAppData = !isMacOS || appType !== 'gui' ? useHostAppData : false;

      const saved = await persistProfile(next, profile.customized, profile);
      onUpdated(saved);
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    } finally {
      saving = false;
    }
  }

  async function persistBackends(next: BackendDecl[]): Promise<boolean> {
    backendsBusy = true;
    backendsError = null;
    try {
      onUpdated(await saveBackends(profile, next));
      return true;
    } catch (err) {
      backendsError = err instanceof Error ? err.message : String(err);
      return false;
    } finally {
      backendsBusy = false;
    }
  }

  async function addBackend() {
    const backendName = newBackendName.trim();
    let backendCommand: string[];
    try {
      backendCommand = splitCommandArgs(newBackendCommand);
    } catch (err) {
      backendsError = err instanceof Error ? err.message : String(err);
      return;
    }
    if (!backendName || backendCommand.length === 0) {
      backendsError = 'Name and command are required.';
      return;
    }
    if (await persistBackends([...backends, { name: backendName, command: backendCommand }])) {
      newBackendName = '';
      newBackendCommand = '';
    }
  }

  function removeBackend(index: number) {
    void persistBackends(backends.filter((_, i) => i !== index));
  }

  async function handleDelete() {
    deleting = true;
    saveError = null;
    try {
      if (profile.launcher.installed) {
        await sessionsApi.removeLauncher(profile.id);
      }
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

  <!-- Desktop Shortcut -->
  <Card class="p-4 space-y-2.5">
    <div class="flex items-center justify-between gap-4">
      <div>
        <div class="flex items-center gap-2">
          <h3 class="text-sm font-semibold">
            {isMacOS ? 'macOS Applications Shortcut' : 'Desktop Application Shortcut'}
          </h3>
          {#if profile.launcher.installed}
            <Badge variant="success">Installed</Badge>
          {/if}
        </div>
        <p class="text-xs text-muted-foreground">
          {#if isMacOS}
            Creates "{profile.name} (Sandboxed).app" in ~/Applications so Spotlight and Finder
            launch it protected.
          {:else}
            Adds "{profile.name} (Sandboxed)" to your app launcher so clicking it starts protected
            automatically.
          {/if}
        </p>
      </div>
      <Switch
        aria-label="Desktop Application Shortcut"
        checked={profile.launcher.installed}
        disabled={togglingLauncher}
        onchange={toggleDesktopLauncher}
      />
    </div>
    {#if isMacOS}
      <p class="text-[11px] text-muted-foreground">
        macOS privacy permissions (Camera, Microphone, Screen Recording) attach separately to the
        wrapper app in System Settings.
      </p>
    {/if}
    {#if profile.launcher.installed && profile.launcher.path}
      <p class="text-[11px] font-mono text-muted-foreground truncate">
        {profile.launcher.path}
      </p>
    {/if}
  </Card>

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
        <Select
          id="launch-apptype"
          bind:value={appType}
          options={[
            { value: 'gui', label: 'Desktop Application (GUI)' },
            { value: 'tui', label: 'Interactive Terminal (TUI)' },
            { value: 'cli', label: 'Command-Line / Service (CLI)' },
          ]}
        />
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

    {#if !isMacOS || appType !== 'gui'}
      <div class="flex items-center justify-between gap-4 border-t border-border pt-3">
        <div>
          <p class="text-xs font-medium">Use the app's host data folders</p>
          <p class="text-[11px] text-muted-foreground">
            Skip the sandboxed config redirect so the app keeps using its real host data folders.
          </p>
        </div>
        <Switch
          aria-label="Use host app data"
          bind:checked={useHostAppData}
        />
      </div>
    {/if}
  </Card>

  <!-- Backends -->
  <Card class="p-4 space-y-3">
    <div>
      <h3 class="text-sm font-semibold">Backends</h3>
      <p class="text-xs text-muted-foreground">
        Launched inside this sandbox when the app starts, in declaration order.
      </p>
    </div>
    {#if backends.length > 0}
      <div class="space-y-1.5">
        {#each backends as backend, i (backend)}
          <div class="flex items-center justify-between gap-2 rounded-md border border-border bg-muted/40 px-3 py-2">
            <div class="min-w-0">
              <p class="text-xs font-medium truncate">{backend.name}</p>
              <p class="text-xs font-mono text-muted-foreground truncate">
                {backend.command.join(' ')}
              </p>
            </div>
            <Button
              variant="ghost"
              size="sm"
              disabled={backendsBusy}
              onclick={() => removeBackend(i)}
            >
              Remove
            </Button>
          </div>
        {/each}
      </div>
    {/if}
    <div class="flex flex-col sm:flex-row gap-2">
      <Input bind:value={newBackendName} placeholder="Name" class="sm:w-44 shrink-0" />
      <Input
        bind:value={newBackendCommand}
        placeholder="Command, e.g. browse serve"
        class="flex-1"
      />
      <Button onclick={addBackend} disabled={backendsBusy}>
        {backendsBusy ? 'Saving…' : 'Add'}
      </Button>
    </div>
    {#if backendsError}
      <p class="text-xs text-destructive">{backendsError}</p>
    {/if}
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
