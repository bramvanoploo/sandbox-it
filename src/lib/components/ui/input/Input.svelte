<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';
  import { cn } from '$lib/utils';

  type Props = HTMLInputAttributes & {
    value?: string;
    ref?: HTMLInputElement | null;
  };

  let {
    class: className = '',
    value = $bindable(''),
    ref = $bindable(null),
    ...restProps
  }: Props = $props();
</script>

<input
  bind:this={ref}
  bind:value
  class={cn(
    'flex h-8 w-full rounded-md border border-input bg-background px-2.5 py-1 text-xs text-foreground placeholder:text-muted-foreground transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50',
    className,
  )}
  {...restProps}
/>
