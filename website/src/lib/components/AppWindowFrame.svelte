<script lang="ts">
  import { Maximize2 } from '@lucide/svelte';
  import { i18n } from '../i18n/index.svelte';
  import { parallax } from '../motion';
  import { theme } from '../theme.svelte';

  interface Props {
    screenshot: string;
    alt: string;
    caption?: string;
    windowTitle?: string;
    parallaxSpeed?: number;
    priority?: boolean;
    onZoom?: (src: string, alt: string, caption?: string) => void;
    class?: string;
  }

  let {
    screenshot,
    alt,
    caption,
    windowTitle = 'Sandbox-It',
    parallaxSpeed = 0,
    priority = false,
    onZoom,
    class: className = '',
  }: Props = $props();

  const src = $derived(`/screenshots/${theme.scheme}/${screenshot}.png`);
</script>

<figure
  use:parallax={{ speed: parallaxSpeed, maxOffset: parallaxSpeed ? 28 : 0 }}
  class="w-full {className}"
>
  <div
    class="overflow-hidden rounded-xl border border-border bg-card shadow-sm transition-shadow hover:shadow-md"
  >
    <div
      class="flex h-9 items-center justify-between border-b border-border bg-muted/50 px-3"
    >
      <div class="flex items-center gap-1.5" aria-hidden="true">
        <span class="size-2.5 rounded-full bg-border"></span>
        <span class="size-2.5 rounded-full bg-border"></span>
        <span class="size-2.5 rounded-full bg-border"></span>
      </div>
      <span class="truncate px-2 text-xs font-medium text-muted-foreground">
        {windowTitle}
      </span>
      {#if onZoom}
        <button
          type="button"
          onclick={() => onZoom(src, alt, caption)}
          aria-label={i18n.messages.common.zoomHint}
          title={i18n.messages.common.zoomHint}
          class="inline-flex size-6 items-center justify-center rounded text-muted-foreground transition-colors hover:bg-accent hover:text-foreground cursor-pointer"
        >
          <Maximize2 class="size-3.5" />
        </button>
      {:else}
        <span class="size-6"></span>
      {/if}
    </div>

    {#if onZoom}
      <button
        type="button"
        onclick={() => onZoom(src, alt, caption)}
        aria-label={`${alt} — ${i18n.messages.common.zoomHint}`}
        class="group relative block w-full cursor-zoom-in overflow-hidden bg-background text-left"
      >
        <img
          {src}
          {alt}
          width="1280"
          height="800"
          loading={priority ? 'eager' : 'lazy'}
          decoding={priority ? 'sync' : 'async'}
          class="block h-auto w-full transition-transform duration-300 group-hover:scale-[1.008]"
        />
      </button>
    {:else}
      <img
        {src}
        {alt}
        width="1280"
        height="800"
        loading={priority ? 'eager' : 'lazy'}
        decoding={priority ? 'sync' : 'async'}
        class="block h-auto w-full bg-background"
      />
    {/if}
  </div>

  {#if caption}
    <figcaption class="mt-2.5 text-center text-xs text-muted-foreground">
      {caption}
    </figcaption>
  {/if}
</figure>
