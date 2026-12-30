<script lang="ts" generics="T extends string">
  import { DropdownMenu as Menu } from 'bits-ui';
  import { ChevronDown } from '@lucide/svelte';
  import { buttonVariants } from '$lib/components/ui/button/Button.svelte';
  import { cn } from '$lib/utils';

  type Props = {
    items: { value: T; label: string }[];
    label: string;
    onselect?: (value: T) => void;
    disabled?: boolean;
    // class styles the wrapper (width, flex item), not the trigger.
    class?: string;
  };

  let {
    items,
    label,
    onselect,
    disabled = false,
    class: className = '',
  }: Props = $props();
</script>

<div class={className}>
  <Menu.Root>
    <Menu.Trigger class={cn(buttonVariants({ variant: 'outline', size: 'sm' }))} {disabled}>
      <span>{label}</span>
      <ChevronDown class="size-3" />
    </Menu.Trigger>
    <Menu.Portal>
      <Menu.Content
        class="z-[60] min-w-max rounded-md border border-input bg-card py-1 shadow-md"
      >
        {#each items as item (item.value)}
          <Menu.Item
            textValue={item.label}
            onSelect={() => onselect?.(item.value)}
            class="cursor-pointer rounded-sm px-2.5 py-1.5 text-xs text-muted-foreground outline-none select-none data-[highlighted]:bg-accent data-[highlighted]:text-accent-foreground"
          >
            {item.label}
          </Menu.Item>
        {/each}
      </Menu.Content>
    </Menu.Portal>
  </Menu.Root>
</div>
