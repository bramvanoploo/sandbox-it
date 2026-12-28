<script lang="ts">
  import { AlertTriangle } from '@lucide/svelte';
  import { i18n } from '../i18n/index.svelte';
</script>

<div
  role="note"
  aria-label={i18n.messages.earlyDev.badge}
  class="border-b border-amber-500/35 bg-amber-500/10 text-amber-950 dark:border-amber-400/30 dark:bg-amber-500/12 dark:text-amber-100"
>
  <div class="mx-auto flex max-w-6xl items-start gap-2.5 px-4 py-2.5 text-xs sm:items-center sm:px-6 sm:text-sm">
    <AlertTriangle
      class="mt-0.5 size-4 shrink-0 text-amber-700 dark:text-amber-400 sm:mt-0"
      aria-hidden="true"
    />
    <p class="leading-snug">
      <strong class="font-semibold text-amber-900 dark:text-amber-300">
        {i18n.messages.earlyDev.badge}:
      </strong>
      {' '}
      <span class="text-amber-950/90 dark:text-amber-100/90">
        {i18n.messages.earlyDev.bannerText}
      </span>
    </p>
  </div>
</div>
