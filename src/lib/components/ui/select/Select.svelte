<script lang="ts">
  import { Select } from 'bits-ui';
  import { ChevronDown } from '@lucide/svelte';

  type Props = {
    options: { value: string; label: string }[];
    value?: string;
    id?: string;
    disabled?: boolean;
    onchange?: (value: string) => void;
    // class styles the wrapper (width, flex item), not the trigger.
    class?: string;
  };

  let {
    options,
    value = $bindable(''),
    id,
    disabled = false,
    onchange,
    class: className = '',
  }: Props = $props();

  // Fall back to the raw value so an unknown value stays visible, not empty.
  const selected = $derived(
    options.find((option) => option.value === value)?.label ?? value,
  );
</script>

<div class={className}>
  <Select.Root
    type="single"
    bind:value={value}
    items={options}
    {disabled}
    onValueChange={(next) => onchange?.(next)}
  >
    <Select.Trigger
      {id}
      class="flex h-8 w-full cursor-pointer items-center justify-between gap-1.5 rounded-md border border-input bg-background px-2.5 text-xs text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50"
    >
      <span class="truncate">{selected}</span>
      <ChevronDown class="size-3.5 shrink-0 text-muted-foreground" />
    </Select.Trigger>
    <Select.Portal>
      <Select.Content
        class="z-[60] w-full min-w-max rounded-md border border-input bg-card py-1 shadow-md"
      >
        <Select.Viewport>
          {#each options as option (option.value)}
            <Select.Item
              value={option.value}
              label={option.label}
              class="cursor-pointer rounded-sm px-2.5 py-1.5 text-xs text-muted-foreground outline-none select-none data-[highlighted]:bg-accent data-[highlighted]:text-accent-foreground data-[selected]:text-foreground"
            >
              {option.label}
            </Select.Item>
          {/each}
        </Select.Viewport>
      </Select.Content>
    </Select.Portal>
  </Select.Root>
</div>