<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import Button from '$lib/components/ui/button/Button.svelte';
  import { settingsStore } from '$lib/settings.svelte';
  import { updatesStore } from '$lib/updates.svelte';

  let busy = $state(false);

  const upd = $derived(updatesStore.state);
  const visible = $derived(
    upd.status === 'available' && !upd.dismissed && settingsStore.appSettings.update_checks,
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
      <p class="font-medium">Update available</p>
      {#if !upd.selfUpdate}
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
    <p class="text-muted-foreground">{upd.current} → {upd.latest}</p>
    {#if upd.selfUpdate}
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
    {:else}
      <Button size="sm" disabled={busy} onclick={() => void start()}>View release</Button>
    {/if}
    {#if upd.error}
      <p class="text-xs text-destructive">{upd.error}</p>
    {/if}
  </div>
{/if}