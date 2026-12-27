<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import Button from '$lib/components/ui/button/Button.svelte';
  import { renderNotes } from '$lib/markdown';
  import { updatesStore } from '$lib/updates.svelte';

  const post = $derived(updatesStore.postUpdate);

  function handleNotesClick(event: MouseEvent) {
    const target = event.target;
    if (!(target instanceof Element)) return;
    const link = target.closest('a[href]');
    if (!link) return;
    const href = link.getAttribute('href') ?? '';
    event.preventDefault();
    if (/^https?:\/\//i.test(href)) {
      void openUrl(href).catch(console.warn);
    }
  }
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
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <div
          class="release-notes text-xs text-muted-foreground max-h-64 overflow-auto"
          onclick={handleNotesClick}
        >
          {@html renderNotes(post.notes)}
        </div>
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

<style>
  /* {@html} content gets no scoped styles, so target it via :global under .release-notes. */
  .release-notes :global(h2),
  .release-notes :global(h3) {
    font-weight: 600;
    color: var(--foreground);
    margin: 0.75rem 0 0.25rem;
  }
  .release-notes :global(h2) { font-size: 0.875rem; }
  .release-notes :global(h3) { font-size: 0.8125rem; }
  .release-notes :global(p) { margin: 0.375rem 0; }
  .release-notes :global(ul) { list-style: disc; padding-left: 1.25rem; margin: 0.25rem 0; }
  .release-notes :global(ol) { list-style: decimal; padding-left: 1.25rem; margin: 0.25rem 0; }
  .release-notes :global(li) { margin: 0.125rem 0; }
  .release-notes :global(code) {
    background: var(--muted);
    padding: 0.05rem 0.3rem;
    border-radius: 0.25rem;
  }
  .release-notes :global(pre) {
    background: var(--muted);
    padding: 0.5rem 0.625rem;
    border-radius: 0.375rem;
    overflow-x: auto;
    margin: 0.375rem 0;
  }
  .release-notes :global(pre code) { background: transparent; padding: 0; }
  .release-notes :global(blockquote) {
    border-left: 2px solid var(--border);
    padding-left: 0.625rem;
    margin: 0.375rem 0;
  }
  .release-notes :global(hr) { border: 0; border-top: 1px solid var(--border); margin: 0.75rem 0; }
  .release-notes :global(a) { color: var(--primary); text-decoration: underline; text-underline-offset: 2px; }
</style>