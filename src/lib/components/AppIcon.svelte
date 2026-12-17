<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import type { AppCategory } from '$lib/types/profile';
  import { fallbackIconFor, resolveIconCache } from '$lib/app-icons';

  let {
    icon,
    category,
    class: className = 'size-4',
  }: { icon?: string | null; category: AppCategory; class?: string } = $props();

  let dataUrl = $state<string | null>(null);
  let imgFailed = $state(false);
  const Fallback = $derived(fallbackIconFor(category));

  $effect(() => {
    const name = icon;
    imgFailed = false;
    dataUrl = null;
    if (!name) {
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

{#if dataUrl && !imgFailed}
  <img src={dataUrl} alt="" class={className} onerror={() => (imgFailed = true)} />
{:else}
  <Fallback class={className} />
{/if}
