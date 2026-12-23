<script lang="ts">
  import { FolderOpen } from '@lucide/svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Input from '$lib/components/ui/input/Input.svelte';
  import { discoveryApi } from '$lib/api/discovery';
  import { autocompleteKeyAction } from '$lib/components/command-autocomplete';

  interface Props {
    value: string;
    placeholder?: string;
    onchange?: (next: string) => void;
    onBrowse?: () => void;
  }

  let {
    value = $bindable(''),
    placeholder = 'e.g. opencode or /usr/local/bin/my-tool',
    onchange,
    onBrowse,
  }: Props = $props();

  let suggestions = $state<string[]>([]);
  let open = $state(false);
  let debounceTimer: ReturnType<typeof setTimeout> | null = null;
  let requestSeq = 0;

  function scheduleLookup(query: string) {
    if (debounceTimer) clearTimeout(debounceTimer);
    if (!query.trim()) {
      suggestions = [];
      open = false;
      return;
    }

    const seq = ++requestSeq;
    debounceTimer = setTimeout(async () => {
      try {
        const items = await discoveryApi.autocompleteCommand(query);
        if (seq !== requestSeq) return;
        suggestions = items;
        open = items.length > 0;
      } catch {
        if (seq !== requestSeq) return;
        suggestions = [];
        open = false;
      }
    }, 80);
  }

  function applyValue(next: string, keepOpen = false) {
    value = next;
    onchange?.(next);
    if (keepOpen) {
      scheduleLookup(next);
    } else {
      open = false;
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    const action = autocompleteKeyAction(e.key, suggestions);
    if (action.kind === 'accept') {
      e.preventDefault();
      applyValue(action.value, action.keepOpen);
    } else if (action.kind === 'close') {
      open = false;
    }
  }
</script>

<div class="relative flex items-center gap-1.5">
  <div class="relative flex-1">
    <Input
      {placeholder}
      class="font-mono"
      value={value}
      oninput={(e) => {
        const next = (e.currentTarget as HTMLInputElement).value;
        value = next;
        onchange?.(next);
        scheduleLookup(next);
      }}
      onfocus={() => {
        if (suggestions.length > 0) open = true;
      }}
      onblur={() => {
        setTimeout(() => {
          open = false;
        }, 120);
      }}
      onkeydown={handleKeydown}
    />

    {#if open && suggestions.length > 0}
      <div
        class="absolute left-0 right-0 top-9 z-30 max-h-44 overflow-auto rounded-md border border-border bg-popover text-popover-foreground shadow-md p-1"
      >
        <div class="px-2 py-0.5 text-[10px] text-muted-foreground flex justify-between">
          <span>Suggestions</span>
          <span>Tab to accept first</span>
        </div>
        {#each suggestions as item, idx (item)}
          <button
            type="button"
            class="w-full text-left px-2 py-1 rounded text-xs font-mono truncate cursor-pointer transition-colors {idx === 0
              ? 'bg-accent text-accent-foreground'
              : 'hover:bg-accent/60'}"
            onmousedown={(e) => {
              e.preventDefault();
              applyValue(item, item.endsWith('/'));
            }}
          >
            {item}
          </button>
        {/each}
      </div>
    {/if}
  </div>

  {#if onBrowse}
    <Button variant="outline" size="sm" onclick={onBrowse}>
      <FolderOpen class="size-3.5" />
      Browse…
    </Button>
  {/if}
</div>
