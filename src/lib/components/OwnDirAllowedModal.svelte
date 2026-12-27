<script lang="ts">
  import { ShieldCheck } from '@lucide/svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import type { OwnDirAllowed } from '$lib/types/session';

  interface Props {
    allowed: OwnDirAllowed;
    onDismiss: () => void;
  }

  let { allowed, onDismiss }: Props = $props();

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') onDismiss();
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div
  class="fixed inset-0 z-50 bg-black/50 backdrop-blur-xs flex items-center justify-center p-4"
  role="dialog"
  aria-modal="true"
  aria-labelledby="own-dir-title"
>
  <Card class="max-w-md w-full p-5 space-y-4 shadow-xl">
    <div class="flex items-start gap-3">
      <div
        class="size-9 rounded-lg bg-primary/15 text-primary flex items-center justify-center shrink-0"
      >
        <ShieldCheck class="size-5" />
      </div>
      <div class="min-w-0 space-y-1">
        <h3 id="own-dir-title" class="text-sm font-semibold">Sandbox settings updated</h3>
        <p class="text-xs text-muted-foreground">
          <strong>{allowed.appName}</strong> could not write its own folder. It is now recorded as an
          allowed folder, so it works the next time the app launches, and stays allowed across preset
          switches.
        </p>
        <ul class="text-xs font-mono bg-muted/70 rounded px-2 py-1.5">
          <li>{allowed.path}</li>
        </ul>
      </div>
    </div>
    <div class="flex justify-end">
      <Button onclick={onDismiss}>Got it</Button>
    </div>
  </Card>
</div>
