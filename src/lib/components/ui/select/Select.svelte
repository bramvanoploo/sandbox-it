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
</script>

<div class={cn('relative', className)}>
  <select
    {id}
    {disabled}
    bind:value
    class="h-8 w-full appearance-none cursor-pointer rounded-md border border-input bg-card px-2.5 pr-7 text-xs text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50"
  >
    {#each options as option (option.value)}
      <option value={option.value}>{option.label}</option>
    {/each}
  </select>
  <ChevronDown
    class="size-3.5 text-muted-foreground absolute right-2 top-1/2 -translate-y-1/2 pointer-events-none"
  />
</div>