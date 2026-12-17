<script lang="ts">
  import { RotateCcw } from '@lucide/svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import { MAX_SCALE, MIN_SCALE } from '$lib/settings';
  import { settingsStore } from '$lib/settings.svelte';

  function handleScaleInput(e: Event) {
    settingsStore.setScale(Number((e.currentTarget as HTMLInputElement).value));
  }
</script>

<div class="max-w-2xl mx-auto space-y-4">
  <Card class="p-5 space-y-4">
    <div>
      <h3 class="text-sm font-semibold">Interface</h3>
      <p class="text-xs text-muted-foreground mt-0.5">
        Scale the size of all content — text, spacing, and icons. The window size stays the same.
      </p>
    </div>

    <div class="flex flex-wrap items-center gap-3">
      <input
        type="range"
        min={MIN_SCALE}
        max={MAX_SCALE}
        step="0.05"
        value={settingsStore.scale}
        oninput={handleScaleInput}
        aria-label="Interface scale"
        class="flex-1 min-w-28 accent-(--primary) cursor-pointer"
      />
      <span class="text-xs tabular-nums w-10 text-right text-muted-foreground">
        {Math.round(settingsStore.scale * 100)}%
      </span>
      <Button
        variant="outline"
        size="sm"
        onclick={() => settingsStore.setScale(1)}
        disabled={settingsStore.scale === 1}
      >
        <RotateCcw class="size-3.5" />
        Reset
      </Button>
    </div>
  </Card>
</div>