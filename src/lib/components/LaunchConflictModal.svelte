<script lang="ts">
  import { AppWindow } from '@lucide/svelte';
  import Badge from '$lib/components/ui/badge/Badge.svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import type { LaunchConflict } from '$lib/types/session';

  interface Props {
    appName: string;
    conflicts: LaunchConflict[];
    onConfirm: () => Promise<void>;
    onCancel: () => void;
  }

  let { appName, conflicts, onConfirm, onCancel }: Props = $props();
  let busy = $state(false);

  async function confirm() {
    if (busy) return;
    busy = true;
    try {
      await onConfirm();
    } finally {
      busy = false;
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape' && !busy) onCancel();
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div
  class="fixed inset-0 z-50 bg-black/50 backdrop-blur-xs flex items-center justify-center p-4"
  role="dialog"
  aria-modal="true"
  aria-labelledby="launch-conflict-title"
>
  <Card class="max-w-md w-full p-5 space-y-4 shadow-xl">
    <div class="flex items-start gap-3">
      <div class="size-9 rounded-lg bg-amber-500/15 text-amber-600 dark:text-amber-400 flex items-center justify-center shrink-0">
        <AppWindow class="size-5" />
      </div>
      <div class="min-w-0 space-y-1">
        <div class="flex items-center gap-2">
          <h3 id="launch-conflict-title" class="text-sm font-semibold">Already Running</h3>
          <Badge variant="outline">{appName}</Badge>
        </div>
        <p class="text-xs text-muted-foreground">
          An instance of <strong>{appName}</strong> is running outside sandbox-it. Starting the
          sandboxed one means stopping it first.
        </p>
        <ul class="text-xs font-mono bg-muted/70 rounded px-2 py-1.5 space-y-0.5">
          {#each conflicts as conflict (conflict.pid)}
            <li>PID {conflict.pid}</li>
          {/each}
        </ul>
      </div>
    </div>

    <div class="flex items-center justify-end gap-2 pt-1 border-t border-border">
      <Button variant="ghost" size="sm" onclick={onCancel} disabled={busy}>
        Cancel
      </Button>
      <Button variant="default" size="sm" onclick={confirm} disabled={busy}>
        {busy ? 'Stopping…' : 'Stop & start sandboxed'}
      </Button>
    </div>
  </Card>
</div>