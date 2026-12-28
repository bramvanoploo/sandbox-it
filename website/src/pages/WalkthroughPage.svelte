<script lang="ts">
  import { onMount } from 'svelte';
  import { ArrowRight, CheckCircle2, ShieldCheck, SlidersHorizontal } from '@lucide/svelte';
  import AppWindowFrame from '../lib/components/AppWindowFrame.svelte';
  import { i18n } from '../lib/i18n/index.svelte';
  import type { TabId } from '../lib/i18n/types';
  import { reveal } from '../lib/motion';
  import { router } from '../lib/router.svelte';
  import { theme } from '../lib/theme.svelte';

  interface Props {
    onZoom: (src: string, alt: string, caption?: string) => void;
  }

  let { onZoom }: Props = $props();

  let wizardMode = $state<'catalog' | 'inference'>('catalog');
  let activeTabId = $state<TabId>('overview');
  let activeSectionId = $state<string>('#step-add');

  const tabs = $derived(i18n.messages.walkthrough.step3.tabs);
  const activeTab = $derived(tabs.find((t) => t.id === activeTabId) ?? tabs[0]);

  const activeWizardShot = $derived(
    wizardMode === 'catalog'
      ? { key: 'wizard-catalog', meta: i18n.messages.walkthrough.step1.catalogShot, note: i18n.messages.walkthrough.step1.catalogNote }
      : { key: 'wizard-inference', meta: i18n.messages.walkthrough.step1.inferenceShot, note: i18n.messages.walkthrough.step1.inferenceNote },
  );

  let tabButtons = $state<Array<HTMLButtonElement | null>>([]);

  function handleTabKeydown(e: KeyboardEvent, index: number) {
    let nextIndex = -1;
    if (e.key === 'ArrowRight') nextIndex = (index + 1) % tabs.length;
    else if (e.key === 'ArrowLeft') nextIndex = (index - 1 + tabs.length) % tabs.length;
    else if (e.key === 'Home') nextIndex = 0;
    else if (e.key === 'End') nextIndex = tabs.length - 1;
    if (nextIndex === -1) return;
    e.preventDefault();
    activeTabId = tabs[nextIndex].id;
    tabButtons[nextIndex]?.focus();
  }

  function scrollToSection(e: MouseEvent, href: string) {
    e.preventDefault();
    activeSectionId = href;
    document.getElementById(href.slice(1))?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }

  onMount(() => {
    const ids = ['step-add', 'step-preset', 'step-tabs', 'step-activity', 'step-launch'];
    if (typeof IntersectionObserver === 'undefined') return;
    const observer = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (entry.isIntersecting) {
            activeSectionId = `#${entry.target.id}`;
            break;
          }
        }
      },
      { rootMargin: '-25% 0px -60% 0px', threshold: 0.05 },
    );
    for (const id of ids) {
      const el = document.getElementById(id);
      if (el) observer.observe(el);
    }
    return () => observer.disconnect();
  });
</script>

<!-- Header -->
<section class="mx-auto max-w-6xl px-4 pt-12 pb-8 sm:px-6 sm:pt-16">
  <div class="max-w-3xl">
    <p class="hero-rise text-xs font-semibold uppercase tracking-widest text-primary">
      {i18n.messages.walkthrough.eyebrow}
    </p>
    <h1 class="hero-rise mt-2 text-3xl font-bold tracking-tight sm:text-5xl leading-tight">
      {i18n.messages.walkthrough.title}
    </h1>
    <p class="hero-rise mt-4 max-w-2xl text-base text-muted-foreground sm:text-lg leading-relaxed">
      {i18n.messages.walkthrough.subtitle}
    </p>
  </div>
</section>

<!-- Sticky 5-step progress strip -->
<div class="sticky top-16 z-30 border-y border-border/80 bg-background/85 backdrop-blur-md">
  <nav
    aria-label={i18n.messages.walkthrough.progressAria}
    class="no-scrollbar mx-auto flex max-w-6xl items-center gap-1 overflow-x-auto px-4 py-2 sm:px-6"
  >
    {#each i18n.messages.walkthrough.progressItems as item (item.href)}
      {@const active = activeSectionId === item.href}
      <a
        href={item.href}
        onclick={(e) => scrollToSection(e, item.href)}
        aria-current={active ? 'location' : undefined}
        class="shrink-0 whitespace-nowrap rounded-md px-2.5 py-1.5 text-xs font-medium transition-colors sm:px-3 sm:text-sm {active
          ? 'bg-primary/12 text-foreground'
          : 'text-muted-foreground hover:bg-accent/70 hover:text-foreground'}"
      >
        {item.label}
      </a>
    {/each}
  </nav>
</div>

<div class="mx-auto max-w-6xl space-y-24 px-4 py-14 sm:px-6 sm:space-y-32 sm:py-20">
  <!-- Step 1: Add any app -->
  <section id="step-add" class="scroll-mt-32">
    <div use:reveal class="max-w-2xl space-y-3">
      <p class="text-xs font-semibold uppercase tracking-widest text-primary">
        {i18n.messages.walkthrough.step1.label}
      </p>
      <h2 class="text-2xl font-bold tracking-tight sm:text-3xl">
        {i18n.messages.walkthrough.step1.title}
      </h2>
      <p class="text-sm text-muted-foreground sm:text-base leading-relaxed">
        {i18n.messages.walkthrough.step1.body}
      </p>
    </div>

    <div
      role="tablist"
      aria-label={i18n.messages.walkthrough.step1.switcherAria}
      class="mt-6 inline-flex rounded-lg border border-border bg-card/80 p-1"
    >
      <button
        type="button"
        role="tab"
        aria-selected={wizardMode === 'catalog'}
        onclick={() => (wizardMode = 'catalog')}
        class="rounded-md px-3.5 py-2 text-xs font-medium transition-colors sm:text-sm cursor-pointer {wizardMode === 'catalog'
          ? 'bg-primary text-primary-foreground'
          : 'text-muted-foreground hover:text-foreground'}"
      >
        {i18n.messages.walkthrough.step1.catalogTab}
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={wizardMode === 'inference'}
        onclick={() => (wizardMode = 'inference')}
        class="rounded-md px-3.5 py-2 text-xs font-medium transition-colors sm:text-sm cursor-pointer {wizardMode === 'inference'
          ? 'bg-primary text-primary-foreground'
          : 'text-muted-foreground hover:text-foreground'}"
      >
        {i18n.messages.walkthrough.step1.inferenceTab}
      </button>
    </div>

    {#key wizardMode}
      <div class="panel-fade mt-5 space-y-4">
        <p class="max-w-2xl text-sm text-foreground/90 leading-relaxed">
          {activeWizardShot.note}
        </p>
        <AppWindowFrame
          screenshot={activeWizardShot.key}
          alt={activeWizardShot.meta.alt}
          caption={activeWizardShot.meta.caption}
          windowTitle={activeWizardShot.meta.windowTitle}
          parallaxSpeed={0.03}
          {onZoom}
        />
      </div>
    {/key}
  </section>

  <!-- Step 2: Pick a protection level -->
  <section id="step-preset" class="scroll-mt-32">
    <div use:reveal class="max-w-2xl space-y-3">
      <p class="text-xs font-semibold uppercase tracking-widest text-primary">
        {i18n.messages.walkthrough.step2.label}
      </p>
      <h2 class="text-2xl font-bold tracking-tight sm:text-3xl">
        {i18n.messages.walkthrough.step2.title}
      </h2>
      <p class="text-sm text-muted-foreground sm:text-base leading-relaxed">
        {i18n.messages.walkthrough.step2.body}
      </p>
      <ul class="space-y-2 pt-2">
        {#each i18n.messages.walkthrough.step2.bullets as bullet (bullet)}
          <li class="flex items-start gap-2.5 text-sm text-foreground/90">
            <CheckCircle2 class="mt-0.5 size-4 shrink-0 text-primary" />
            <span>{bullet}</span>
          </li>
        {/each}
      </ul>
    </div>

    <div class="mt-8">
      <AppWindowFrame
        screenshot="tab-overview"
        alt={i18n.messages.walkthrough.step2.shot.alt}
        caption={i18n.messages.walkthrough.step2.shot.caption}
        windowTitle={i18n.messages.walkthrough.step2.shot.windowTitle}
        parallaxSpeed={0.03}
        {onZoom}
      />
    </div>
  </section>

  <!-- Step 3: Interactive 7-tab explorer -->
  <section id="step-tabs" class="scroll-mt-32">
    <div use:reveal class="max-w-2xl space-y-3">
      <p class="text-xs font-semibold uppercase tracking-widest text-primary">
        {i18n.messages.walkthrough.step3.label}
      </p>
      <h2 class="text-2xl font-bold tracking-tight sm:text-3xl">
        {i18n.messages.walkthrough.step3.title}
      </h2>
      <p class="text-sm text-muted-foreground sm:text-base leading-relaxed">
        {i18n.messages.walkthrough.step3.body}
      </p>
    </div>

    <!-- App-styled Chrome -->
    <div
      use:reveal
      class="mt-8 overflow-hidden rounded-xl border border-border bg-card/90 shadow-sm backdrop-blur-sm"
    >
      <!-- Simulated app header -->
      <div class="border-b border-border bg-muted/40 px-4 pt-4 sm:px-6">
        <div class="flex flex-wrap items-center justify-between gap-2 pb-3">
          <div class="flex flex-wrap items-center gap-2">
            <span class="text-base font-semibold text-foreground">
              {i18n.messages.walkthrough.step3.appHeaderName}
            </span>
            <span class="rounded-md border border-border bg-background/70 px-2 py-0.5 text-xs text-muted-foreground">
              {i18n.messages.walkthrough.step3.appHeaderSub}
            </span>
          </div>
          <span
            class="inline-flex items-center gap-1.5 rounded-full border border-emerald-500/30 bg-emerald-500/12 px-2.5 py-0.5 text-xs font-medium text-emerald-700 dark:text-emerald-400"
          >
            <ShieldCheck class="size-3.5" />
            {i18n.messages.walkthrough.step3.protectedBadge}
          </span>
        </div>

        <!-- Horizontal 7-tab strip -->
        <div
          role="tablist"
          aria-label={i18n.messages.walkthrough.step3.tablistAria}
          class="no-scrollbar flex items-center gap-1 overflow-x-auto"
        >
          {#each tabs as tab, idx (tab.id)}
            {@const selected = tab.id === activeTabId}
            <button
              bind:this={tabButtons[idx]}
              id={`explorer-tab-${tab.id}`}
              type="button"
              role="tab"
              aria-selected={selected}
              aria-controls={`explorer-panel-${tab.id}`}
              tabindex={selected ? 0 : -1}
              onclick={() => (activeTabId = tab.id)}
              onkeydown={(e) => handleTabKeydown(e, idx)}
              class="shrink-0 whitespace-nowrap border-b-2 px-3 py-2.5 text-xs font-medium transition-colors sm:text-sm cursor-pointer {selected
                ? 'border-primary text-foreground'
                : 'border-transparent text-muted-foreground hover:text-foreground'}"
            >
              {tab.label}
            </button>
          {/each}
        </div>
      </div>

      <!-- Active tab panel -->
      {#key activeTab.id}
        <div
          id={`explorer-panel-${activeTab.id}`}
          role="tabpanel"
          aria-labelledby={`explorer-tab-${activeTab.id}`}
          class="panel-fade p-4 sm:p-6"
        >
          <div class="grid gap-6 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.6fr)] lg:items-start">
            <div class="space-y-4">
              <div>
                <h3 class="text-xl font-semibold text-foreground">{activeTab.label}</h3>
                <p class="mt-1.5 text-sm text-muted-foreground leading-relaxed">
                  {activeTab.summary}
                </p>
              </div>
              <ul class="space-y-2.5">
                {#each activeTab.points as point (point)}
                  <li class="flex items-start gap-2.5 text-sm text-foreground/90">
                    <CheckCircle2 class="mt-0.5 size-4 shrink-0 text-primary" />
                    <span>{point}</span>
                  </li>
                {/each}
              </ul>
            </div>

            <button
              type="button"
              onclick={() =>
                onZoom(
                  `/screenshots/${theme.scheme}/${activeTab.screenshot}.png`,
                  activeTab.screenshotMeta.alt,
                  activeTab.screenshotMeta.caption,
                )}
              aria-label={`${activeTab.screenshotMeta.alt} — ${i18n.messages.common.zoomHint}`}
              class="group block w-full cursor-zoom-in overflow-hidden rounded-lg border border-border bg-background text-left"
            >
              <img
                src={`/screenshots/${theme.scheme}/${activeTab.screenshot}.png`}
                alt={activeTab.screenshotMeta.alt}
                width="1280"
                height="800"
                loading="lazy"
                class="block h-auto w-full transition-transform duration-300 group-hover:scale-[1.008]"
              />
            </button>
          </div>
        </div>
      {/key}

      <!-- Calm Expert mode note -->
      <div class="flex items-start gap-3 border-t border-border bg-muted/30 px-4 py-4 sm:px-6">
        <SlidersHorizontal class="mt-0.5 size-4 shrink-0 text-primary" />
        <div class="text-xs text-muted-foreground sm:text-sm leading-relaxed">
          <span class="font-semibold text-foreground">
            {i18n.messages.walkthrough.step3.expertNoteTitle}:
          </span>
          {i18n.messages.walkthrough.step3.expertNoteBody}
        </div>
      </div>
    </div>
  </section>

  <!-- Step 4: Live Activity -->
  <section id="step-activity" class="scroll-mt-32">
    <div use:reveal class="max-w-2xl space-y-3">
      <p class="text-xs font-semibold uppercase tracking-widest text-primary">
        {i18n.messages.walkthrough.step4.label}
      </p>
      <h2 class="text-2xl font-bold tracking-tight sm:text-3xl">
        {i18n.messages.walkthrough.step4.title}
      </h2>
      <p class="text-sm text-muted-foreground sm:text-base leading-relaxed">
        {i18n.messages.walkthrough.step4.body}
      </p>
      <ul class="space-y-2 pt-2">
        {#each i18n.messages.walkthrough.step4.bullets as bullet (bullet)}
          <li class="flex items-start gap-2.5 text-sm text-foreground/90">
            <CheckCircle2 class="mt-0.5 size-4 shrink-0 text-primary" />
            <span>{bullet}</span>
          </li>
        {/each}
      </ul>
      <div class="mt-4 rounded-lg border border-border bg-card/75 p-4">
        <p class="text-sm font-semibold text-foreground">
          {i18n.messages.walkthrough.step4.safetyTitle}
        </p>
        <p class="mt-1 text-sm text-muted-foreground leading-relaxed">
          {i18n.messages.walkthrough.step4.safetyBody}
        </p>
      </div>
    </div>

    <div class="mt-8">
      <AppWindowFrame
        screenshot="tab-activity"
        alt={i18n.messages.walkthrough.step4.shot.alt}
        caption={i18n.messages.walkthrough.step4.shot.caption}
        windowTitle={i18n.messages.walkthrough.step4.shot.windowTitle}
        parallaxSpeed={0.03}
        {onZoom}
      />
    </div>
  </section>

  <!-- Step 5: Launch your way -->
  <section id="step-launch" class="scroll-mt-32">
    <div use:reveal class="max-w-2xl space-y-3">
      <p class="text-xs font-semibold uppercase tracking-widest text-primary">
        {i18n.messages.walkthrough.step5.label}
      </p>
      <h2 class="text-2xl font-bold tracking-tight sm:text-3xl">
        {i18n.messages.walkthrough.step5.title}
      </h2>
      <p class="text-sm text-muted-foreground sm:text-base leading-relaxed">
        {i18n.messages.walkthrough.step5.body}
      </p>
      <ul class="space-y-2 pt-2">
        {#each i18n.messages.walkthrough.step5.bullets as bullet (bullet)}
          <li class="flex items-start gap-2.5 text-sm text-foreground/90">
            <CheckCircle2 class="mt-0.5 size-4 shrink-0 text-primary" />
            <span>{bullet}</span>
          </li>
        {/each}
      </ul>
    </div>

    <div class="mt-8">
      <AppWindowFrame
        screenshot="tab-launch"
        alt={i18n.messages.walkthrough.step5.shot.alt}
        caption={i18n.messages.walkthrough.step5.shot.caption}
        windowTitle={i18n.messages.walkthrough.step5.shot.windowTitle}
        parallaxSpeed={0.03}
        {onZoom}
      />
    </div>
  </section>

  <!-- Guided Next Step -->
  <section
    use:reveal
    class="flex flex-col justify-between gap-6 rounded-xl border border-border bg-card/85 p-8 backdrop-blur-sm sm:flex-row sm:items-center sm:p-10"
  >
    <div class="max-w-xl space-y-2">
      <p class="text-xs font-semibold uppercase tracking-widest text-primary">
        {i18n.messages.common.nextStepLabel}
      </p>
      <h2 class="text-2xl font-bold tracking-tight">{i18n.messages.walkthrough.nextTitle}</h2>
      <p class="text-sm text-muted-foreground sm:text-base leading-relaxed">
        {i18n.messages.walkthrough.nextBody}
      </p>
    </div>
    <div class="flex shrink-0 flex-col gap-2 sm:items-end">
      <a
        href="/features"
        onclick={(e) => {
          e.preventDefault();
          router.navigate('features');
        }}
        class="inline-flex min-h-11 items-center justify-center gap-2 rounded-md bg-primary px-5 py-2.5 text-sm font-medium text-primary-foreground transition-opacity hover:opacity-90"
      >
        {i18n.messages.walkthrough.nextCta}
        <ArrowRight class="size-4 rtl:rotate-180" />
      </a>
      <a
        href="/download"
        onclick={(e) => {
          e.preventDefault();
          router.navigate('download');
        }}
        class="text-xs font-medium text-muted-foreground transition-colors hover:text-foreground"
      >
        {i18n.messages.walkthrough.skipToDownload}
      </a>
    </div>
  </section>
</div>
