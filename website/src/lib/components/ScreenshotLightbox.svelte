<script lang="ts">
  import { X } from '@lucide/svelte';
  import { i18n } from '../i18n/index.svelte';

  interface Props {
    src: string;
    alt: string;
    caption?: string;
    onClose: () => void;
  }

  let { src, alt, caption, onClose }: Props = $props();

  let closeBtn = $state<HTMLButtonElement | null>(null);

  $effect(() => {
    closeBtn?.focus();
  });

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      onClose();
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div
  role="dialog"
  aria-modal="true"
  aria-label={alt}
  tabindex="-1"
  onclick={(e) => {
    if (e.target === e.currentTarget) onClose();
  }}
  onkeydown={handleKeydown}
  class="fixed inset-0 z-[90] flex flex-col items-center justify-center bg-background/92 p-4 backdrop-blur-md sm:p-6"
>
  <button
    bind:this={closeBtn}
    type="button"
    onclick={onClose}
    aria-label={i18n.messages.common.closeLightbox}
    class="fixed top-4 right-4 inline-flex size-10 items-center justify-center rounded-full border border-border bg-card text-foreground shadow-sm transition-colors hover:bg-accent cursor-pointer"
  >
    <X class="size-5" />
  </button>

  <div class="max-h-[86vh] w-full max-w-6xl overflow-hidden rounded-xl border border-border bg-card shadow-lg">
    <img {src} {alt} class="block max-h-[86vh] w-full object-contain bg-background" />
  </div>

  {#if caption}
    <p class="mt-3 max-w-2xl text-center text-sm text-muted-foreground">{caption}</p>
  {/if}
</div>
