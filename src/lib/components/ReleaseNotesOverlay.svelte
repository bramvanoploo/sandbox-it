<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import Button from '$lib/components/ui/button/Button.svelte';
  import { updatesStore } from '$lib/updates.svelte';

  const post = $derived(updatesStore.postUpdate);
</script>

{#if post?.needsOverlay}
  <div
    class="fixed inset-0 z-50 bg-black/50 backdrop-blur-xs flex items-center justify-center p-4"
    role="dialog"
    aria-modal="true"
    aria-label="Release notes"
  >
    <div class="w-full max-w-md rounded-lg border border-border bg-background p-5 space-y-3">
      <h2 class="text-sm font-semibold">Sandbox-It updated to {post.version}</h2>
      {#if post.notes}
        <p class="text-xs text-muted-foreground whitespace-pre-wrap max-h-64 overflow-auto">
          {post.notes}
        </p>
      {/if}
      <div class="flex items-center justify-between gap-2 pt-1">
        <button
          type="button"
          onclick={() => void openUrl(post.htmlUrl).catch(console.warn)}
          class="text-xs text-primary underline underline-offset-2 cursor-pointer"
        >
          View on GitHub
        </button>
        <Button size="sm" onclick={() => void updatesStore.markNotesSeen()}>Got it</Button>
      </div>
    </div>
  </div>
{/if}