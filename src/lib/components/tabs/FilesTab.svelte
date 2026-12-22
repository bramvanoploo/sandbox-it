<script lang="ts">
  import { FilePlus, FolderPlus, Trash2 } from '@lucide/svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import Input from '$lib/components/ui/input/Input.svelte';
  import Switch from '$lib/components/ui/switch/Switch.svelte';
  import ModifiedField from '$lib/components/ModifiedField.svelte';
  import { ownFileConflict } from '$lib/app-compat';
  import { discoveryApi } from '$lib/api/discovery';
  import { diffSandbox } from '$lib/preset-diff';
  import type { SandboxFieldKey } from '$lib/preset-diff';
  import type { AppProfile, FilesystemPathEntry, SandboxRuntimeConfig } from '$lib/types/profile';
  import { entryPath } from '$lib/utils';
  import { appendPathEntry, cloneProfile, persistProfile, resetSandboxField } from './profile-edit';

  interface Props {
    profile: AppProfile;
    expertMode: boolean;
    isMacOS?: boolean;
    baseline: SandboxRuntimeConfig;
    onUpdated: (profile: AppProfile) => void;
  }

  let { profile, expertMode, isMacOS = false, baseline, onUpdated }: Props = $props();

  let saving = $state(false);
  let saveError = $state<string | null>(null);

  const fs = $derived(profile.sandbox.filesystem);
  const changed = $derived(diffSandbox({ sandbox: profile.sandbox, baseline, inference: profile.inferenceServers }));

  async function resetAction(key: SandboxFieldKey) {
    saving = true;
    saveError = null;
    try {
      onUpdated(await resetSandboxField(profile, key, baseline));
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    } finally {
      saving = false;
    }
  }

  async function persist(mutated: AppProfile) {
    saving = true;
    saveError = null;
    try {
      onUpdated(await persistProfile(mutated));
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    } finally {
      saving = false;
    }
  }

  type ListField = 'allowWrite' | 'denyWrite' | 'denyRead' | 'allowRead';

  function currentList(field: ListField): FilesystemPathEntry[] {
    return fs[field] ?? [];
  }

  const typedPath = $state<Record<ListField, string>>({
    allowWrite: '',
    denyWrite: '',
    denyRead: '',
    allowRead: '',
  });

  async function addPath(field: ListField, title: string, directory: boolean, typed?: string) {
    const path =
      typed !== undefined
        ? typed.trim()
        : directory
          ? await discoveryApi.pickFolder(title)
          : await discoveryApi.pickFile(title);
    if (!path) return;
    if (field === 'denyRead' || field === 'denyWrite') {
      const conflict = ownFileConflict(profile, field, path);
      if (conflict) {
        saveError = conflict;
        return;
      }
    }
    const next = cloneProfile(profile);
    if (!appendPathEntry(next, field, path)) {
      saveError = `${path} is already in this list.`;
      return;
    }
    await persist(next);
  }

  async function removeEntry(field: ListField, entry: FilesystemPathEntry) {
    const next = cloneProfile(profile);
    next.sandbox.filesystem[field] = currentList(field).filter(
      (item) => entryPath(item) !== entryPath(entry),
    );
    await persist(next);
  }

  async function toggleLiteral(field: ListField, entry: FilesystemPathEntry, literal: boolean) {
    const next = cloneProfile(profile);
    const list = next.sandbox.filesystem[field] ?? [];
    const index = list.findIndex((item) => entryPath(item) === entryPath(entry));
    if (index === -1) return;
    list[index] = literal ? { path: entryPath(entry), literal: true } : entryPath(entry);
    await persist(next);
  }

  async function setFilesystemDisabled(disabled: boolean) {
    const next = cloneProfile(profile);
    if (disabled) next.sandbox.filesystem.disabled = true;
    else delete next.sandbox.filesystem.disabled;
    await persist(next);
  }

  async function setAllowGitConfig(allowed: boolean) {
    const next = cloneProfile(profile);
    if (allowed) next.sandbox.filesystem.allowGitConfig = true;
    else delete next.sandbox.filesystem.allowGitConfig;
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

  <Card class="p-4 space-y-4">
    <div>
      <h3 class="text-sm font-semibold">Files & Folders</h3>
      <p class="text-xs text-muted-foreground">
        Control what this app can see and change on disk.
      </p>
    </div>

    <!-- Can edit -->
    <div class="space-y-2">
      <div class="flex items-center justify-between gap-2">
        <div>
          <p class="text-xs font-medium">Can edit</p>
          <p class="text-[11px] text-muted-foreground">
            Folders this app can read and change. Everything else stays read-only.
          </p>
        </div>
        <div class="flex items-center gap-2">
          {#if changed.has('fs.allowWrite')}
            <ModifiedField onReset={() => resetAction('fs.allowWrite')} disabled={saving} />
          {/if}
          <Button
            variant="outline"
            size="sm"
            onclick={() => addPath('allowWrite', 'Allow app to edit folder', true)}
            disabled={saving}
          >
            <FolderPlus class="size-3.5" />
            Add folder
          </Button>
          <Button
            variant="outline"
            size="sm"
            onclick={() => addPath('allowWrite', 'Allow app to edit file', false)}
            disabled={saving}
          >
            <FilePlus class="size-3.5" />
            Add file
          </Button>
        </div>
      </div>
      <div class="flex gap-2">
        <Input
          bind:value={typedPath.allowWrite}
          placeholder={isMacOS ? '~/Downloads, ~/Library/Application Support/App' : '~/Downloads, ~/.config/app'}
        />
        <Button
          variant="outline"
          size="sm"
          onclick={() => addPath('allowWrite', 'Allow app to edit folder', true, typedPath.allowWrite)}
          disabled={saving}
        >
          Add
        </Button>
      </div>
      {#if currentList('allowWrite').length === 0}
        <p class="text-xs text-muted-foreground">None — everything is read-only.</p>
      {:else}
        <div class="divide-y divide-border rounded-md border border-border bg-muted/60">
          {#each currentList('allowWrite') as entry (entryPath(entry) + (typeof entry === 'string' ? '' : '!'))}
            <div class="flex items-center justify-between gap-2 px-3 py-2">
              <span class="text-xs font-mono truncate min-w-0">{entryPath(entry)}</span>
              <div class="flex items-center gap-2 shrink-0">
                {#if expertMode}
                  <Switch
                    aria-label="Exact match"
                    title="Exact match: use the path as typed, no wildcards"
                    checked={typeof entry !== 'string'}
                    disabled={saving}
                    onchange={(on) => toggleLiteral('allowWrite', entry, on)}
                  />
                {/if}
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label="Remove"
                  onclick={() => removeEntry('allowWrite', entry)}
                  disabled={saving}
                >
                  <Trash2 class="size-3.5 text-muted-foreground" />
                </Button>
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </div>

    <!-- Can't edit -->
    <div class="space-y-2 border-t border-border pt-4">
      <div class="flex items-center justify-between gap-2">
        <div>
          <p class="text-xs font-medium">Can't edit</p>
          <p class="text-[11px] text-muted-foreground">
            Blocks editing, even inside folders the app can edit.
          </p>
        </div>
        <div class="flex items-center gap-2">
          {#if changed.has('fs.denyWrite')}
            <ModifiedField onReset={() => resetAction('fs.denyWrite')} disabled={saving} />
          {/if}
          <Button
            variant="outline"
            size="sm"
            onclick={() => addPath('denyWrite', 'Block editing in folder', true)}
            disabled={saving}
          >
            <FolderPlus class="size-3.5" />
            Add folder
          </Button>
          <Button
            variant="outline"
            size="sm"
            onclick={() => addPath('denyWrite', 'Block editing in file', false)}
            disabled={saving}
          >
            <FilePlus class="size-3.5" />
            Add file
          </Button>
        </div>
      </div>
      <div class="flex gap-2">
        <Input
          bind:value={typedPath.denyWrite}
          placeholder={isMacOS ? '~/Downloads, ~/Library/Application Support/App' : '~/Downloads, ~/.config/app'}
        />
        <Button
          variant="outline"
          size="sm"
          onclick={() => addPath('denyWrite', 'Block editing in folder', true, typedPath.denyWrite)}
          disabled={saving}
        >
          Add
        </Button>
      </div>
      {#if currentList('denyWrite').length === 0}
        <p class="text-xs text-muted-foreground">None.</p>
      {:else}
        <div class="divide-y divide-border rounded-md border border-border bg-muted/60">
          {#each currentList('denyWrite') as entry (entryPath(entry) + (typeof entry === 'string' ? '' : '!'))}
            {@const conflict = ownFileConflict(profile, 'denyWrite', entry)}
            <div class="flex items-center justify-between gap-2 px-3 py-2">
              <div class="min-w-0 flex items-center gap-1.5">
                <span class="text-xs font-mono truncate min-w-0" title={conflict}>{entryPath(entry)}</span>
                {#if conflict}
                  <span class="size-1.5 rounded-full bg-destructive shrink-0" title={conflict}></span>
                {/if}
              </div>
              <div class="flex items-center gap-2 shrink-0">
                {#if expertMode}
                  <Switch
                    aria-label="Exact match"
                    title="Exact match: use the path as typed, no wildcards"
                    checked={typeof entry !== 'string'}
                    disabled={saving}
                    onchange={(on) => toggleLiteral('denyWrite', entry, on)}
                  />
                {/if}
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label="Remove"
                  onclick={() => removeEntry('denyWrite', entry)}
                  disabled={saving}
                >
                  <Trash2 class="size-3.5 text-muted-foreground" />
                </Button>
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </div>

    <!-- Hidden -->
    <div class="space-y-2 border-t border-border pt-4">
      <div class="flex items-center justify-between gap-2">
        <div>
          <p class="text-xs font-medium">Hidden</p>
          <p class="text-[11px] text-muted-foreground">
            The app cannot see these folders at all. Wildcards (*, ?) match many paths here.
          </p>
        </div>
        <div class="flex items-center gap-2">
          {#if changed.has('fs.denyRead')}
            <ModifiedField onReset={() => resetAction('fs.denyRead')} disabled={saving} />
          {/if}
          <Button
            variant="outline"
            size="sm"
            onclick={() => addPath('denyRead', 'Hide folder from app', true)}
            disabled={saving}
          >
            <FolderPlus class="size-3.5" />
            Add folder
          </Button>
          <Button
            variant="outline"
            size="sm"
            onclick={() => addPath('denyRead', 'Hide file from app', false)}
            disabled={saving}
          >
            <FilePlus class="size-3.5" />
            Add file
          </Button>
        </div>
      </div>
      <div class="flex gap-2">
        <Input bind:value={typedPath.denyRead} placeholder="~/.ssh, ~/.aws/*" />
        <Button
          variant="outline"
          size="sm"
          onclick={() => addPath('denyRead', 'Hide folder from app', true, typedPath.denyRead)}
          disabled={saving}
        >
          Add
        </Button>
      </div>
      {#if currentList('denyRead').length === 0}
        <p class="text-xs text-muted-foreground">Nothing is hidden.</p>
      {:else}
        <div class="divide-y divide-border rounded-md border border-border bg-muted/60">
          {#each currentList('denyRead') as entry (entryPath(entry) + (typeof entry === 'string' ? '' : '!'))}
            {@const conflict = ownFileConflict(profile, 'denyRead', entry)}
            <div class="flex items-center justify-between gap-2 px-3 py-2">
              <div class="min-w-0 flex items-center gap-1.5">
                <span class="text-xs font-mono truncate min-w-0" title={conflict}>{entryPath(entry)}</span>
                {#if conflict}
                  <span class="size-1.5 rounded-full bg-destructive shrink-0" title={conflict}></span>
                {/if}
              </div>
              <div class="flex items-center gap-2 shrink-0">
                {#if expertMode}
                  <Switch
                    aria-label="Exact match"
                    title="Exact match: use the path as typed, no wildcards"
                    checked={typeof entry !== 'string'}
                    disabled={saving}
                    onchange={(on) => toggleLiteral('denyRead', entry, on)}
                  />
                {/if}
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label="Remove"
                  onclick={() => removeEntry('denyRead', entry)}
                  disabled={saving}
                >
                  <Trash2 class="size-3.5 text-muted-foreground" />
                </Button>
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </div>

    <!-- Visible even if hidden -->
    {#if currentList('denyRead').length > 0}
      <div class="space-y-2 border-t border-border pt-4">
        <div class="flex items-center justify-between gap-2">
          <div>
            <p class="text-xs font-medium">Visible even if hidden</p>
            <p class="text-[11px] text-muted-foreground">
              Lets the app see a hidden folder again. Wildcards (*, ?) work here.
            </p>
          </div>
          <div class="flex items-center gap-2">
            {#if changed.has('fs.allowRead')}
              <ModifiedField onReset={() => resetAction('fs.allowRead')} disabled={saving} />
            {/if}
            <Button
              variant="outline"
              size="sm"
              onclick={() => addPath('allowRead', 'Show hidden folder to app', true)}
              disabled={saving}
            >
              <FolderPlus class="size-3.5" />
              Add folder
            </Button>
            <Button
              variant="outline"
              size="sm"
              onclick={() => addPath('allowRead', 'Show hidden file to app', false)}
              disabled={saving}
            >
              <FilePlus class="size-3.5" />
              Add file
            </Button>
          </div>
        </div>
        <div class="flex gap-2">
          <Input bind:value={typedPath.allowRead} placeholder="~/.ssh" />
          <Button
            variant="outline"
            size="sm"
            onclick={() => addPath('allowRead', 'Show hidden folder to app', true, typedPath.allowRead)}
            disabled={saving}
          >
            Add
          </Button>
        </div>
        {#if currentList('allowRead').length === 0}
          <p class="text-xs text-muted-foreground">None.</p>
        {:else}
          <div class="divide-y divide-border rounded-md border border-border bg-muted/60">
            {#each currentList('allowRead') as entry (entryPath(entry) + (typeof entry === 'string' ? '' : '!'))}
              <div class="flex items-center justify-between gap-2 px-3 py-2">
                <span class="text-xs font-mono truncate min-w-0">{entryPath(entry)}</span>
                <div class="flex items-center gap-2 shrink-0">
                  {#if expertMode}
                    <Switch
                      aria-label="Exact match"
                      title="Exact match: use the path as typed, no wildcards"
                      checked={typeof entry !== 'string'}
                      disabled={saving}
                      onchange={(on) => toggleLiteral('allowRead', entry, on)}
                    />
                  {/if}
                  <Button
                    variant="ghost"
                    size="icon"
                    aria-label="Remove"
                    onclick={() => removeEntry('allowRead', entry)}
                    disabled={saving}
                  >
                    <Trash2 class="size-3.5 text-muted-foreground" />
                  </Button>
                </div>
              </div>
            {/each}
          </div>
        {/if}
      </div>
    {/if}
  </Card>

  {#if expertMode}
    <Card class="p-4 space-y-3">
      <div>
        <h3 class="text-sm font-semibold">Expert filesystem controls</h3>
        <p class="text-xs text-muted-foreground">Advanced switches that change the sandbox rules.</p>
        <p class="text-[11px] text-muted-foreground mt-1">
          Exact match off: wildcards in the path match many paths. On: this path only, exactly as
          typed.
        </p>
      </div>

      <div class="flex items-center justify-between gap-4 rounded-md border border-border bg-muted/60 px-3 py-2.5">
        <div class="min-w-0">
          <p class="text-xs font-medium">No filesystem protection</p>
          <p class="text-[11px] text-destructive">
            Turns off all file rules — the app can read and write everything.
          </p>
        </div>
        <div class="flex items-center gap-2 shrink-0">
          {#if changed.has('fs.disabled')}
            <ModifiedField onReset={() => resetAction('fs.disabled')} disabled={saving} />
          {/if}
          <Switch
            aria-label="No filesystem protection"
            checked={fs.disabled ?? false}
            disabled={saving}
            onchange={setFilesystemDisabled}
          />
        </div>
      </div>

      <div class="flex items-center justify-between gap-4 rounded-md border border-border bg-muted/60 px-3 py-2.5">
        <div class="min-w-0">
          <p class="text-xs font-medium">Allow .git/config writes</p>
          <p class="text-[11px] text-muted-foreground">
            The app can change .git/config even when project folders are read-only.
          </p>
        </div>
        <div class="flex items-center gap-2 shrink-0">
          {#if changed.has('fs.allowGitConfig')}
            <ModifiedField onReset={() => resetAction('fs.allowGitConfig')} disabled={saving} />
          {/if}
          <Switch
            aria-label="Allow .git/config writes"
            checked={fs.allowGitConfig ?? false}
            disabled={saving}
            onchange={setAllowGitConfig}
          />
        </div>
      </div>
    </Card>
  {/if}
</div>