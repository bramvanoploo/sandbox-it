<script lang="ts">
  import { RotateCcw } from '@lucide/svelte';
  import { releaseInfo } from 'virtual:release-info';
  import BrandLogo from './BrandLogo.svelte';
  import { AVAILABLE_LOCALES, i18n } from '../i18n/index.svelte';
  import type { Locale } from '../i18n/types';
  import { router, routePath, type RouteId } from '../router.svelte';

  interface Props {
    onReplayIntro: () => void;
  }

  let { onReplayIntro }: Props = $props();

  const navItems = $derived<Array<{ id: RouteId; label: string }>>([
    { id: 'home', label: i18n.messages.nav.home },
    { id: 'walkthrough', label: i18n.messages.nav.walkthrough },
    { id: 'features', label: i18n.messages.nav.features },
    { id: 'download', label: i18n.messages.nav.download },
  ]);

  function go(e: MouseEvent, id: RouteId) {
    e.preventDefault();
    router.navigate(id);
  }
</script>

<footer class="relative z-10 mt-20 border-t border-border/80 bg-card/40 backdrop-blur-sm">
  <div class="mx-auto max-w-6xl px-4 py-12 sm:px-6">
    <div class="flex flex-col justify-between gap-8 md:flex-row md:items-start">
      <div class="max-w-sm space-y-3">
        <a
          href="/"
          onclick={(e) => go(e, 'home')}
          class="inline-flex items-center rounded-md"
        >
          <BrandLogo variant="horizontal" size={26} />
        </a>
        <p class="text-sm text-muted-foreground leading-relaxed">
          {i18n.messages.footer.tagline}
        </p>
        <div class="flex flex-wrap items-center gap-3 pt-1">
          <button
            type="button"
            onclick={onReplayIntro}
            class="inline-flex items-center gap-1.5 rounded-md border border-border bg-background/80 px-2.5 py-1.5 text-xs font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground cursor-pointer"
          >
            <RotateCcw class="size-3.5" />
            {i18n.messages.footer.replayIntro}
          </button>

          {#if AVAILABLE_LOCALES.length > 1}
            <label class="inline-flex items-center gap-1.5 text-xs text-muted-foreground">
              <span>{i18n.messages.common.languageLabel}</span>
              <select
                value={i18n.locale}
                onchange={(e) =>
                  i18n.setLocale((e.currentTarget as HTMLSelectElement).value as Locale)}
                class="rounded-md border border-border bg-background px-2 py-1 text-xs text-foreground"
              >
                {#each AVAILABLE_LOCALES as loc (loc)}
                  <option value={loc}>{loc.toUpperCase()}</option>
                {/each}
              </select>
            </label>
          {/if}
        </div>
      </div>

      <div class="flex flex-wrap gap-10 text-sm">
        <div class="flex flex-col gap-2">
          {#each navItems as item (item.id)}
            <a
              href={routePath(item.id)}
              onclick={(e) => go(e, item.id)}
              class="text-muted-foreground transition-colors hover:text-foreground"
            >
              {item.label}
            </a>
          {/each}
        </div>

        <div class="flex flex-col gap-2">
          <a
            href="https://github.com/bramvanoploo/sandbox-it"
            target="_blank"
            rel="noopener noreferrer"
            class="text-muted-foreground transition-colors hover:text-foreground"
          >
            {i18n.messages.footer.github}
          </a>
          <a
            href="https://github.com/bramvanoploo/sandbox-it/blob/main/docs/usage.md"
            target="_blank"
            rel="noopener noreferrer"
            class="text-muted-foreground transition-colors hover:text-foreground"
          >
            {i18n.messages.footer.docs}
          </a>
          <a
            href="https://github.com/bramvanoploo/sandbox-runtime"
            target="_blank"
            rel="noopener noreferrer"
            class="text-muted-foreground transition-colors hover:text-foreground"
          >
            {i18n.messages.footer.engine}
          </a>
          <a
            href="https://github.com/bramvanoploo/sandbox-it/blob/main/LICENSE"
            target="_blank"
            rel="noopener noreferrer"
            class="text-muted-foreground transition-colors hover:text-foreground"
          >
            {i18n.messages.footer.license}
          </a>
        </div>
      </div>
    </div>

    <div
      class="mt-10 flex flex-wrap items-center justify-between gap-3 border-t border-border/70 pt-6 text-xs text-muted-foreground"
    >
      <span class="tabular-nums">
        Sandbox-It {i18n.t(i18n.messages.common.badgeVersion, { version: releaseInfo.version })}
      </span>
      <a
        href="https://sandbox-it.sudo.systems"
        class="hover:text-foreground transition-colors"
      >
        sandbox-it.sudo.systems
      </a>
    </div>
  </div>
</footer>
