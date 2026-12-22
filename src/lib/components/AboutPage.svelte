<script lang="ts">
  import { onMount } from 'svelte';
  import { ExternalLink } from '@lucide/svelte';
  import BrandLogo from '$lib/components/BrandLogo.svelte';
  import { isTauri } from '@tauri-apps/api/core';
  import { getVersion } from '@tauri-apps/api/app';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';

  const REPO_URL = 'https://github.com/bramvanoploo/sandbox-it';
  const ISSUES_URL = `${REPO_URL}/issues`;

  // Browser dev has no Tauri version source; the shipped app always reports one.
  let version = $state('dev');

  onMount(async () => {
    if (!isTauri()) return;
    try {
      version = await getVersion();
    } catch {
      // Keep the dev fallback
    }
  });
</script>

<div class="max-w-2xl mx-auto space-y-4">
  <Card class="p-6">
    <div class="flex items-center gap-3">
      <div
        class="size-12 rounded-xl bg-primary/10 flex items-center justify-center shrink-0"
      >
        <BrandLogo variant="mark" size={34} />
      </div>
      <div class="min-w-0">
        <h3 class="text-base font-semibold truncate">Sandbox-It</h3>
        <p class="text-xs text-muted-foreground mt-0.5">Version {version}</p>
      </div>
    </div>

    <p class="text-xs text-muted-foreground mt-4">Developed by Bram van Oploo.</p>

    <div class="flex flex-wrap items-center gap-2 mt-4">
      <Button variant="outline" size="sm" onclick={() => void openUrl(REPO_URL).catch(console.warn)}>
        <ExternalLink class="size-3.5" />
        GitHub
      </Button>
      <Button
        variant="outline"
        size="sm"
        onclick={() => void openUrl(ISSUES_URL).catch(console.warn)}
      >
        <ExternalLink class="size-3.5" />
        Report an issue
      </Button>
    </div>
  </Card>
</div>