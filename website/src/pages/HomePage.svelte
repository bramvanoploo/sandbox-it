<script lang="ts">
  import { ArrowRight, Cpu, Download, EyeOff, Lock, Play, ShieldCheck, SlidersHorizontal, Sparkles } from '@lucide/svelte';
  import { releaseInfo } from 'virtual:release-info';
  import AppWindowFrame from '../lib/components/AppWindowFrame.svelte';
  import { i18n } from '../lib/i18n/index.svelte';
  import { reveal } from '../lib/motion';
  import { router } from '../lib/router.svelte';

  interface Props {
    onZoom: (src: string, alt: string, caption?: string) => void;
  }

  let { onZoom }: Props = $props();

  const problemIcons = [EyeOff, Cpu, Lock];
  const stepIcons = [Sparkles, SlidersHorizontal, Play];
</script>

<!-- Hero -->
<section class="mx-auto max-w-6xl px-4 pt-12 pb-16 sm:px-6 sm:pt-18 sm:pb-24">
  <div class="mx-auto max-w-3xl text-center">
    <div
      class="hero-rise inline-flex items-center gap-2 rounded-full border border-border bg-card/75 px-3.5 py-1 text-xs font-medium text-muted-foreground backdrop-blur-sm"
    >
      <ShieldCheck class="size-3.5 text-primary" />
      <span class="tabular-nums">
        {i18n.t(i18n.messages.home.badge, { version: releaseInfo.version })}
      </span>
    </div>

    <h1
      class="hero-rise mt-6 text-4xl font-bold tracking-tight text-balance text-foreground sm:text-5xl lg:text-6xl leading-[1.08]"
      style="animation-delay: 60ms;"
    >
      {i18n.messages.home.title}
    </h1>

    <p
      class="hero-rise mx-auto mt-6 max-w-2xl text-base text-muted-foreground sm:text-lg leading-relaxed"
      style="animation-delay: 120ms;"
    >
      {i18n.messages.home.subtitle}
    </p>

    <div
      class="hero-rise mt-8 flex flex-wrap items-center justify-center gap-3"
      style="animation-delay: 180ms;"
    >
      <a
        href="/walkthrough"
        onclick={(e) => {
          e.preventDefault();
          router.navigate('walkthrough');
        }}
        class="inline-flex min-h-11 items-center gap-2 rounded-md bg-primary px-5 py-2.5 text-sm font-medium text-primary-foreground transition-opacity hover:opacity-90"
      >
        {i18n.messages.home.primaryCta}
        <ArrowRight class="size-4 rtl:rotate-180" />
      </a>

      <a
        href="/download"
        onclick={(e) => {
          e.preventDefault();
          router.navigate('download');
        }}
        class="inline-flex min-h-11 items-center gap-2 rounded-md border border-border bg-card/85 px-5 py-2.5 text-sm font-medium text-foreground backdrop-blur-sm transition-colors hover:bg-accent"
      >
        <Download class="size-4" />
        {i18n.t(i18n.messages.home.secondaryCta, { version: releaseInfo.version })}
      </a>
    </div>
  </div>

  <div class="hero-rise mt-12 sm:mt-16" style="animation-delay: 240ms;">
    <AppWindowFrame
      screenshot="hero-overview"
      alt={i18n.messages.home.heroScreenshot.alt}
      caption={i18n.messages.home.heroScreenshot.caption}
      windowTitle={i18n.messages.home.heroScreenshot.windowTitle}
      parallaxSpeed={0.045}
      priority
      {onZoom}
      class="mx-auto max-w-5xl"
    />
  </div>
</section>

<!-- Problem Section -->
<section class="mx-auto max-w-6xl px-4 py-16 sm:px-6 sm:py-24">
  <div use:reveal class="max-w-2xl">
    <p class="text-xs font-semibold uppercase tracking-widest text-primary">
      {i18n.messages.home.problemEyebrow}
    </p>
    <h2 class="mt-2 text-3xl font-bold tracking-tight sm:text-4xl leading-tight">
      {i18n.messages.home.problemTitle}
    </h2>
    <p class="mt-3 text-base text-muted-foreground leading-relaxed">
      {i18n.messages.home.problemSubtitle}
    </p>
  </div>

  <div class="mt-10 divide-y divide-border rounded-xl border border-border bg-card/75 backdrop-blur-sm">
    {#each i18n.messages.home.problems as item, i (item.number)}
      {@const Icon = problemIcons[i] ?? Lock}
      <div
        use:reveal={{ delay: i * 70 }}
        class="grid gap-4 p-6 sm:grid-cols-[auto_1fr] sm:items-start sm:gap-6 sm:p-8"
      >
        <div class="flex items-center gap-3 sm:flex-col sm:items-start sm:gap-2">
          <span class="inline-flex size-10 items-center justify-center rounded-lg bg-primary/10 text-primary">
            <Icon class="size-5" />
          </span>
          <span class="text-xs font-semibold tabular-nums text-muted-foreground">
            {item.number}
          </span>
        </div>
        <div class="max-w-2xl space-y-1.5">
          <h3 class="text-lg font-semibold text-foreground">{item.title}</h3>
          <p class="text-sm text-muted-foreground sm:text-base leading-relaxed">{item.body}</p>
        </div>
      </div>
    {/each}
  </div>
</section>

<!-- Three-step Promise -->
<section class="mx-auto max-w-6xl px-4 py-16 sm:px-6 sm:py-24">
  <div use:reveal class="max-w-2xl">
    <p class="text-xs font-semibold uppercase tracking-widest text-primary">
      {i18n.messages.home.promiseEyebrow}
    </p>
    <h2 class="mt-2 text-3xl font-bold tracking-tight sm:text-4xl leading-tight">
      {i18n.messages.home.promiseTitle}
    </h2>
    <p class="mt-3 text-base text-muted-foreground leading-relaxed">
      {i18n.messages.home.promiseSubtitle}
    </p>
  </div>

  <div class="mt-10 grid gap-5 md:grid-cols-3">
    {#each i18n.messages.home.steps as step, i (step.number)}
      {@const Icon = stepIcons[i] ?? ShieldCheck}
      <div
        use:reveal={{ delay: i * 80 }}
        class="flex flex-col rounded-xl border border-border bg-card/80 p-6 backdrop-blur-sm"
      >
        <div class="flex items-center justify-between">
          <span class="inline-flex size-10 items-center justify-center rounded-lg bg-primary/10 text-primary">
            <Icon class="size-5" />
          </span>
          <span
            class="inline-flex size-7 items-center justify-center rounded-full border border-border text-xs font-semibold tabular-nums text-muted-foreground"
          >
            {step.number}
          </span>
        </div>
        <h3 class="mt-5 text-lg font-semibold">{step.title}</h3>
        <p class="mt-2 text-sm text-muted-foreground leading-relaxed">{step.body}</p>
      </div>
    {/each}
  </div>
</section>

<!-- Guided Next Step -->
<section class="mx-auto max-w-6xl px-4 pt-8 pb-8 sm:px-6">
  <div
    use:reveal
    class="flex flex-col justify-between gap-6 rounded-xl border border-border bg-card/85 p-8 backdrop-blur-sm sm:flex-row sm:items-center sm:p-10"
  >
    <div class="max-w-xl space-y-2">
      <p class="text-xs font-semibold uppercase tracking-widest text-primary">
        {i18n.messages.common.nextStepLabel}
      </p>
      <h2 class="text-2xl font-bold tracking-tight">{i18n.messages.home.nextTitle}</h2>
      <p class="text-sm text-muted-foreground sm:text-base leading-relaxed">
        {i18n.messages.home.nextBody}
      </p>
    </div>
    <a
      href="/walkthrough"
      onclick={(e) => {
        e.preventDefault();
        router.navigate('walkthrough');
      }}
      class="inline-flex min-h-11 shrink-0 items-center justify-center gap-2 rounded-md bg-primary px-5 py-2.5 text-sm font-medium text-primary-foreground transition-opacity hover:opacity-90"
    >
      {i18n.messages.home.nextCta}
      <ArrowRight class="size-4 rtl:rotate-180" />
    </a>
  </div>
</section>
