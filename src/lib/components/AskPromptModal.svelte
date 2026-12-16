<script lang="ts">
  import { ShieldAlert } from '@lucide/svelte';
  import Badge from '$lib/components/ui/badge/Badge.svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import type { AskDecision, PendingAsk } from '$lib/types/session';

  interface Props {
    ask: PendingAsk;
    appName: string;
    onRespond: (requestId: string, decision: AskDecision) => Promise<void>;
  }

  let { ask, appName, onRespond }: Props = $props();
  let busy = $state(false);

  const hostPort = $derived(
    ask.host.includes(':') && !ask.host.startsWith('[')
      ? `[${ask.host}]:${ask.port}`
      : `${ask.host}:${ask.port}`,
  );

  async function decide(decision: AskDecision) {
    if (busy) return;
    busy = true;
    try {
      await onRespond(ask.requestId, decision);
    } finally {
      busy = false;
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      void decide('deny');
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div
  class="fixed inset-0 z-50 bg-black/50 backdrop-blur-xs flex items-center justify-center p-4"
  role="dialog"
  aria-modal="true"
  aria-labelledby="ask-prompt-title"
>
  <Card class="max-w-md w-full p-5 space-y-4 shadow-xl">
    <div class="flex items-start gap-3">
      <div class="size-9 rounded-lg bg-amber-500/15 text-amber-600 dark:text-amber-400 flex items-center justify-center shrink-0">
        <ShieldAlert class="size-5" />
      </div>
      <div class="min-w-0 space-y-1">
        <div class="flex items-center gap-2">
          <h3 id="ask-prompt-title" class="text-sm font-semibold">Connection Request</h3>
          <Badge variant="outline">{appName}</Badge>
        </div>
        <p class="text-xs text-muted-foreground">
          <strong>{appName}</strong> is trying to connect to:
        </p>
        <p class="text-xs font-mono bg-muted/70 rounded px-2 py-1 break-all">{hostPort}</p>
      </div>
    </div>

    <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
      <Button variant="default" onclick={() => decide('allow_once')} disabled={busy}>
        Allow Once
      </Button>
      <Button variant="secondary" onclick={() => decide('allow_session')} disabled={busy}>
        Allow This Session
      </Button>
      <Button variant="outline" onclick={() => decide('always_allow')} disabled={busy}>
        Always Allow
      </Button>
      <Button variant="outline" onclick={() => decide('never_ask')} disabled={busy}>
        Never Ask Again
      </Button>
    </div>

    <div class="flex items-center justify-between pt-1 border-t border-border">
      <span class="text-[11px] text-muted-foreground">Unanswered requests time out safely.</span>
      <Button variant="ghost" size="sm" onclick={() => decide('deny')} disabled={busy}>
        Keep Blocked
      </Button>
    </div>
  </Card>
</div>
