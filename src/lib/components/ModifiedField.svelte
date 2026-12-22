<script lang="ts">
  import { RotateCcw } from '@lucide/svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import ModifiedPill from '$lib/components/ModifiedPill.svelte';

  interface Props {
    onReset: () => void;
    disabled?: boolean;
  }
  let { onReset, disabled = false }: Props = $props();
</script>

<span class="inline-flex items-center gap-0.5 shrink-0">
  <ModifiedPill />
  <Button
    variant="ghost"
    size="icon"
    class="size-6"
    aria-label="Reset to the preset's default value"
    title="Reset to the preset's default value"
    onclick={onReset}
    disabled={disabled}
  >
    <RotateCcw class="size-3 text-muted-foreground" />
  </Button>
</span>