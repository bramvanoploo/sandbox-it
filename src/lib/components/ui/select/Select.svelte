<script lang="ts">
  import { ChevronDown } from '@lucide/svelte';
  import { cn } from '$lib/utils';

  type Props = {
    options: ReadonlyArray<{ value: string; label: string }>;
    value?: string;
    id?: string;
    disabled?: boolean;
    class?: string;
  };

  let {
    options,
    value = $bindable(''),
    id,
    disabled = false,
    class: className = '',
  }: Props = $props();

  let open = $state(false);
  let root = $state<HTMLDivElement | null>(null);

  const selected = $derived(
    options.find((option) => option.value === value)?.label ?? '',
  );

  function pick(next: string) {
    value = next;
    open = false;
  }

  $effect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') open = false;
    };
    const onClick = (e: MouseEvent) => {
      if (root && !root.contains(e.target as Node)) open = false;
    };
    window.addEventListener('keydown', onKey);
    window.addEventListener('click', onClick);
    return () => {
      window.removeEventListener('keydown', onKey);
      window.removeEventListener('click', onClick);
    };
  });
</script>

<div class="relative" bind:this={root}>
  <button
    {id}
    type="button"
    disabled={disabled}
    aria-haspopup="listbox"
    aria-expanded={open}
    onclick={() => (open = !open)}
    class={cn(
      'flex h-8 w-full cursor-pointer items-center justify-between gap-1.5 rounded-md border border-input bg-card px-2.5 text-xs text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50',
      className,
    )}
  >
    <span class="truncate">{selected}</span>
    <ChevronDown class="size-3.5 shrink-0 text-muted-foreground" />
  </button>
  {#if open}
    <ul
      role="listbox"
      class="absolute z-50 mt-1 w-full min-w-max rounded-md border border-input bg-card py-1 shadow-md"
    >
      {#each options as option (option.value)}
        <li role="option" aria-selected={option.value === value}>
          <button
            type="button"
            onclick={() => pick(option.value)}
            class={cn(
              'w-full cursor-pointer px-2.5 py-1.5 text-left text-xs hover:bg-accent',
              option.value === value ? 'text-foreground' : 'text-muted-foreground',
            )}
          >
            {option.label}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>