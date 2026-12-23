<script lang="ts">
  import { Plus, Trash2 } from '@lucide/svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Input from '$lib/components/ui/input/Input.svelte';
  import { serializeParameters } from '$lib/api/profiles';
  import {
    addParameterRow,
    removeParameterRow,
    updateParameterRow,
  } from '$lib/components/parameters-editor';
  import type { CommandParameter } from '$lib/types/profile';

  interface Props {
    parameters: CommandParameter[];
    onchange?: (next: CommandParameter[]) => void;
  }

  let { parameters = $bindable([]), onchange }: Props = $props();

  const serializedPreview = $derived(serializeParameters(parameters));

  function updateRow(index: number, patch: Partial<CommandParameter>) {
    const next = updateParameterRow(parameters, index, patch);
    parameters = next;
    onchange?.(next);
  }

  function addRow() {
    const next = addParameterRow(parameters);
    parameters = next;
    onchange?.(next);
  }

  function removeRow(index: number) {
    const next = removeParameterRow(parameters, index);
    parameters = next;
    onchange?.(next);
  }
</script>

<div class="space-y-2">
  {#if parameters.length === 0}
    <p class="text-xs text-muted-foreground">
      No extra launch parameters added.
    </p>
  {:else}
    <div class="space-y-1.5">
      {#each parameters as row, idx (idx)}
        <div class="flex items-center gap-1.5">
          <Input
            aria-label="Parameter flag"
            placeholder="--flag or -v"
            class="flex-1 font-mono"
            value={row.flag}
            oninput={(e) => updateRow(idx, { flag: (e.currentTarget as HTMLInputElement).value })}
          />
          <Input
            aria-label="Parameter value"
            placeholder="Value (optional)"
            class="flex-1 font-mono"
            value={row.value ?? ''}
            oninput={(e) => {
              const raw = (e.currentTarget as HTMLInputElement).value;
              updateRow(idx, { value: raw.length > 0 ? raw : null });
            }}
          />
          <Button
            variant="ghost"
            size="icon"
            aria-label="Remove parameter"
            onclick={() => removeRow(idx)}
          >
            <Trash2 class="size-3.5 text-muted-foreground" />
          </Button>
        </div>
      {/each}
    </div>
  {/if}

  <div class="flex items-center justify-between gap-2 pt-0.5">
    <Button variant="outline" size="sm" onclick={addRow}>
      <Plus class="size-3.5" />
      Add parameter
    </Button>

    {#if serializedPreview.length > 0}
      <p class="text-[11px] font-mono text-muted-foreground truncate">
        Args: {serializedPreview.join(' ')}
      </p>
    {/if}
  </div>
</div>
