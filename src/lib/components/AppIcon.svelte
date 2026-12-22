<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import type { AppCategory } from '$lib/types/profile';
  import { fallbackIconFor, resolveIconCache } from '$lib/app-icons';

  let {
    icon,
    category,
    class: className = 'size-4',
  }: { icon?: string | null; category: AppCategory; class?: string } = $props();

  let hostEl = $state<HTMLSpanElement | null>(null);
  let visible = $state(false);
  let dataUrl = $state<string | null>(null);
  let imgFailed = $state(false);
  const Fallback = $derived(fallbackIconFor(category));

  $effect(() => {
    const name = icon;
    if (visible) return;
    if (
      typeof IntersectionObserver === 'undefined' ||
      (name && resolveIconCache.has(name))
    ) {
      visible = true;
      return;
    }
    if (!hostEl) return;
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((e) => e.isIntersecting)) {
          visible = true;
          observer.disconnect();
        }
      },
      { rootMargin: '120px' },
    );
    observer.observe(hostEl);
    return () => observer.disconnect();
  });

  $effect(() => {
    const name = icon;
    imgFailed = false;
    dataUrl = null;
    if (!name || !visible) {
      return;
    }
    if (resolveIconCache.has(name)) {
      dataUrl = resolveIconCache.get(name) ?? null;
      return;
    }
    void invoke<string | null>('get_app_icon', { name }).then(
      (url) => {
        resolveIconCache.set(name, url);
        if (icon === name) dataUrl = url;
      },
      () => {
        resolveIconCache.set(name, null);
        if (icon === name) dataUrl = null;
      },
    );
  });
</script>

<span bind:this={hostEl} class="inline-flex shrink-0 {className}">
  {#if dataUrl && !imgFailed}
    <img src={dataUrl} alt="" class="size-full object-contain" onerror={() => (imgFailed = true)} />
  {:else}
    <Fallback class="size-full" />
  {/if}
</span>
