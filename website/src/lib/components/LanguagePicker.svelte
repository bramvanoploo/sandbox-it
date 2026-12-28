<script lang="ts">
  import { Check, ChevronDown, Globe } from '@lucide/svelte';
  import { i18n, LOCALE_META } from '../i18n/index.svelte';
  import type { Locale } from '../i18n/types';

  interface Props {
    direction?: 'down' | 'up';
    align?: 'end' | 'start';
    fullWidth?: boolean;
  }

  let { direction = 'down', align = 'end', fullWidth = false }: Props = $props();

  let open = $state(false);
  let containerEl = $state<HTMLDivElement | null>(null);
  let triggerEl = $state<HTMLButtonElement | null>(null);

  function selectLocale(code: Locale) {
    open = false;
    void i18n.setLocale(code);
    triggerEl?.focus();
  }

  function handleWindowClick(e: MouseEvent) {
    if (!open || !containerEl) return;
    if (!containerEl.contains(e.target as Node)) {
      open = false;
    }
  }

  function handleWindowKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape' && open) {
      open = false;
      triggerEl?.focus();
    }
  }
</script>

<svelte:window onclick={handleWindowClick} onkeydown={handleWindowKeydown} />

<div bind:this={containerEl} class="relative {fullWidth ? 'w-full' : 'inline-block'}">
  <button
    bind:this={triggerEl}
    type="button"
    onclick={() => (open = !open)}
    aria-haspopup="listbox"
    aria-expanded={open}
    aria-label={`${i18n.messages.common.languageLabel}: ${i18n.meta.nativeName}`}
    title={`${i18n.messages.common.languageLabel}: ${i18n.meta.nativeName}`}
    class="inline-flex h-9 items-center justify-between gap-1.5 rounded-md border border-border bg-card/70 px-2.5 text-xs font-medium text-foreground transition-colors hover:bg-accent cursor-pointer {fullWidth
      ? 'min-h-11 w-full px-3 text-sm'
      : ''}"
  >
    <span class="inline-flex items-center gap-1.5">
      <Globe class="size-4 text-muted-foreground" />
      <span class={fullWidth ? '' : 'uppercase tabular-nums'}>
        {fullWidth ? i18n.meta.nativeName : i18n.locale}
      </span>
    </span>
    <ChevronDown class="size-3.5 text-muted-foreground transition-transform {open ? 'rotate-180' : ''}" />
  </button>

  {#if open}
    <div
      role="listbox"
      aria-label={i18n.messages.common.languageLabel}
      class="absolute z-50 max-h-80 overflow-y-auto rounded-lg border border-border bg-popover p-1.5 text-popover-foreground shadow-md {direction ===
      'up'
        ? 'bottom-full mb-2'
        : 'top-full mt-2'} {align === 'start' ? 'start-0' : 'end-0'} {fullWidth
        ? 'w-full'
        : 'w-64'}"
    >
      <div class="grid gap-0.5 {fullWidth ? 'grid-cols-2' : 'grid-cols-1 sm:grid-cols-2'}">
        {#each LOCALE_META as meta (meta.code)}
          {@const active = i18n.locale === meta.code}
          <button
            type="button"
            role="option"
            aria-selected={active}
            onclick={() => selectLocale(meta.code)}
            class="flex items-center justify-between gap-2 rounded-md px-2.5 py-2 text-start text-xs transition-colors cursor-pointer {active
              ? 'bg-primary/12 font-medium text-foreground'
              : 'text-foreground hover:bg-accent'}"
          >
            <span dir={meta.dir} class="truncate">{meta.nativeName}</span>
            <span class="inline-flex shrink-0 items-center gap-1">
              {#if active}
                <Check class="size-3.5 text-primary" />
              {:else}
                <span class="text-[10px] uppercase text-muted-foreground">{meta.code}</span>
              {/if}
            </span>
          </button>
        {/each}
      </div>
    </div>
  {/if}
</div>
