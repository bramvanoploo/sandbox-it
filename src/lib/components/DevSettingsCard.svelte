<script lang="ts">
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';
  import Switch from '$lib/components/ui/switch/Switch.svelte';
  import { updatesStore } from '$lib/updates.svelte';

  let demo = $state<'available' | 'error' | null>(null);

  function setDemo(kind: 'available' | 'error', checked: boolean) {
    demo = checked ? kind : null;
    if (checked) {
      void updatesStore.demo(kind);
    } else {
      void updatesStore.stopDemo();
    }
  }
</script>

{#if import.meta.env.DEV}
  <Card class="p-5 space-y-3">
    <div>
      <h3 class="text-sm font-semibold">Development</h3>
      <p class="text-xs text-muted-foreground mt-0.5">
        Dev-only controls. Uses mock update data and never appears in production builds.
      </p>
    </div>

    <div class="flex items-center justify-between gap-3">
      <div class="min-w-0">
        <p class="text-xs font-medium">Simulate update available</p>
        <p class="text-xs text-muted-foreground">Emit a mock available update state.</p>
      </div>
      <Switch
        checked={demo === 'available'}
        aria-label="Simulate update available"
        onchange={(checked) => setDemo('available', checked)}
      />
    </div>

    <div class="flex items-center justify-between gap-3">
      <div class="min-w-0">
        <p class="text-xs font-medium">Simulate update error</p>
        <p class="text-xs text-muted-foreground">Emit a mock update error state.</p>
      </div>
      <Switch
        checked={demo === 'error'}
        aria-label="Simulate update error"
        onchange={(checked) => setDemo('error', checked)}
      />
    </div>

    <div class="flex items-center justify-between gap-3">
      <div class="min-w-0">
        <p class="text-xs font-medium">Release notes</p>
        <p class="text-xs text-muted-foreground">Show the release notes overlay.</p>
      </div>
      <Button variant="outline" size="sm" onclick={() => updatesStore.showDemoNotes()}>
        Show release notes
      </Button>
    </div>
  </Card>
{/if}
