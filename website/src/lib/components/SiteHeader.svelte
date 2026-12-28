<script lang="ts">
  import { Download, Menu, Moon, Sun, X } from '@lucide/svelte';
  import { releaseInfo } from 'virtual:release-info';
  import BrandLogo from './BrandLogo.svelte';
  import LanguagePicker from './LanguagePicker.svelte';
  import { i18n } from '../i18n/index.svelte';
  import { router, routePath, type RouteId } from '../router.svelte';
  import { theme } from '../theme.svelte';

  let menuOpen = $state(false);

  const navItems = $derived<Array<{ id: RouteId; label: string }>>([
    { id: 'home', label: i18n.messages.nav.home },
    { id: 'walkthrough', label: i18n.messages.nav.walkthrough },
    { id: 'features', label: i18n.messages.nav.features },
    { id: 'download', label: i18n.messages.nav.download },
  ]);

  function go(e: MouseEvent, id: RouteId) {
    e.preventDefault();
    menuOpen = false;
    router.navigate(id);
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape' && menuOpen) {
      menuOpen = false;
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<a
  href="#main-content"
  class="sr-only focus:not-sr-only focus:fixed focus:top-3 focus:left-3 focus:z-[100] focus:rounded-md focus:bg-primary focus:px-3 focus:py-2 focus:text-sm focus:font-medium focus:text-primary-foreground"
>
  {i18n.messages.common.skipToContent}
</a>

<header
  class="sticky top-0 z-50 border-b border-border/80 bg-background/80 backdrop-blur-md"
>
  <div class="mx-auto flex h-16 max-w-6xl items-center justify-between gap-4 px-4 sm:px-6">
    <a
      href="/"
      aria-label={i18n.messages.common.brandLabel}
      onclick={(e) => go(e, 'home')}
      class="inline-flex shrink-0 items-center rounded-md py-1"
    >
      <BrandLogo variant="horizontal" size={28} />
    </a>

    <nav
      aria-label={i18n.messages.nav.primaryAria}
      class="hidden items-center gap-1 md:flex"
    >
      {#each navItems as item (item.id)}
        {@const active = router.current === item.id}
        <a
          href={routePath(item.id)}
          aria-current={active ? 'page' : undefined}
          onclick={(e) => go(e, item.id)}
          class="rounded-md px-3 py-1.5 text-sm font-medium transition-colors {active
            ? 'bg-primary/12 text-foreground'
            : 'text-muted-foreground hover:bg-accent/70 hover:text-foreground'}"
        >
          {item.label}
        </a>
      {/each}
    </nav>

    <div class="flex items-center gap-2">
      <span
        class="hidden rounded-full border border-border bg-card/70 px-2.5 py-0.5 text-xs font-medium tabular-nums text-muted-foreground lg:inline-flex"
      >
        {i18n.t(i18n.messages.common.badgeVersion, { version: releaseInfo.version })}
      </span>

      <div class="hidden sm:block">
        <LanguagePicker />
      </div>

      <button
        type="button"
        onclick={() => theme.toggle()}
        aria-label={theme.scheme === 'dark'
          ? i18n.messages.common.switchToLight
          : i18n.messages.common.switchToDark}
        title={theme.scheme === 'dark'
          ? i18n.messages.common.switchToLight
          : i18n.messages.common.switchToDark}
        class="inline-flex size-9 items-center justify-center rounded-md border border-border bg-card/70 text-foreground transition-colors hover:bg-accent cursor-pointer"
      >
        {#if theme.scheme === 'dark'}
          <Sun class="size-4" />
        {:else}
          <Moon class="size-4" />
        {/if}
      </button>

      <a
        href="/download"
        onclick={(e) => go(e, 'download')}
        class="hidden items-center gap-1.5 rounded-md bg-primary px-3.5 py-2 text-sm font-medium text-primary-foreground transition-opacity hover:opacity-90 sm:inline-flex"
      >
        <Download class="size-4" />
        {i18n.messages.nav.downloadCta}
      </a>

      <button
        type="button"
        onclick={() => (menuOpen = !menuOpen)}
        aria-expanded={menuOpen}
        aria-label={menuOpen ? i18n.messages.common.closeMenu : i18n.messages.common.openMenu}
        class="inline-flex size-9 items-center justify-center rounded-md border border-border bg-card/70 text-foreground transition-colors hover:bg-accent md:hidden cursor-pointer"
      >
        {#if menuOpen}
          <X class="size-4" />
        {:else}
          <Menu class="size-4" />
        {/if}
      </button>
    </div>
  </div>

  {#if menuOpen}
    <div class="border-t border-border bg-background/95 px-4 py-3 backdrop-blur-md md:hidden">
      <nav aria-label={i18n.messages.nav.primaryAria} class="flex flex-col gap-1">
        {#each navItems as item (item.id)}
          {@const active = router.current === item.id}
          <a
            href={routePath(item.id)}
            aria-current={active ? 'page' : undefined}
            onclick={(e) => go(e, item.id)}
            class="flex min-h-11 items-center rounded-md px-3 text-sm font-medium transition-colors {active
              ? 'bg-primary/12 text-foreground'
              : 'text-muted-foreground hover:bg-accent hover:text-foreground'}"
          >
            {item.label}
          </a>
        {/each}
      </nav>
      <div class="mt-3 border-t border-border/70 pt-3 sm:hidden">
        <LanguagePicker fullWidth align="start" />
      </div>
    </div>
  {/if}
</header>
