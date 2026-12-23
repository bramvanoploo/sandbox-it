<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import Button from '$lib/components/ui/button/Button.svelte';
  import { settingsStore } from '$lib/settings.svelte';
  import { updatesStore } from '$lib/updates.svelte';

  let busy = $state(false);

  const upd = $derived(updatesStore.state);
  const visible = $derived(
    settingsStore.appSettings.update_checks &&
      !upd.dismissed &&
      (upd.status === 'available' || upd.status === 'downloading' || upd.status === 'error'),
  );

  async function start() {
    busy = true;
    try {
      await updatesStore.startUpdate();
    } finally {
      busy = false;
    }
  }
</script>

{#if visible}
  <div class="rounded-md border border-border px-2.5 py-2 text-xs space-y-1.5" role="status">
    <div class="flex items-start justify-between gap-1">
      <p class="font-medium">
        {#if upd.status === 'available'}
          Update available
        {:else if upd.status === 'downloading'}
          Downloading update
        {:else}
          Update failed
        {/if}
      </p>
      {#if !upd.selfUpdate && upd.latest}
        <button
          type="button"
          onclick={() => void updatesStore.dismiss()}
          class="text-muted-foreground hover:text-foreground cursor-pointer"
          aria-label="Dismiss update notice"
        >
          ×
        </button>
      {/if}
    </div>
    {#if upd.status === 'available'}
      <p class="text-muted-foreground">{upd.current} → {upd.latest}</p>
      <div class="flex items-center justify-between gap-1.5">
        <Button size="sm" disabled={busy} onclick={() => void start()}>Update</Button>
        {#if upd.htmlUrl}
          <button
            type="button"
            onclick={() => upd.htmlUrl && void openUrl(upd.htmlUrl).catch(console.warn)}
            class="text-primary underline underline-offset-2 cursor-pointer"
          >
            Release notes
          </button>
        {/if}
      </div>
    {:else if upd.status === 'downloading'}
      <p class="text-muted-foreground">Installing {upd.latest ?? 'the update'}…</p>
    {:else}
      {#if upd.error}
        <p class="text-xs text-destructive">{upd.error}</p>
      {/if}
      <Button size="sm" disabled={busy} onclick={() => void start()}>
        {upd.selfUpdate ? 'Retry update' : 'View release'}
      </Button>
    {/if}
  </div>
{/if}