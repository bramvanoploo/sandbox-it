<script lang="ts">
  import {
    AlertTriangle,
    AppWindow,
    ArrowRight,
    Cpu,
    FileLock2,
    Globe,
    KeyRound,
    LayoutDashboard,
    RefreshCw,
    ShieldCheck,
    Sparkles,
    VideoOff,
  } from '@lucide/svelte';
  import AppWindowFrame from '../lib/components/AppWindowFrame.svelte';
  import { i18n } from '../lib/i18n/index.svelte';
  import { reveal } from '../lib/motion';
  import { router } from '../lib/router.svelte';

  interface Props {
    onZoom: (src: string, alt: string, caption?: string) => void;
  }

  let { onZoom }: Props = $props();

  const pillarIcons = [KeyRound, Globe, FileLock2, VideoOff];
  const highlightIcons = [Sparkles, Cpu, ShieldCheck, AppWindow, LayoutDashboard, RefreshCw];
</script>

<!-- Header -->
<section class="mx-auto max-w-6xl px-4 pt-12 pb-10 sm:px-6 sm:pt-16">
  <div class="max-w-3xl">
    <p class="hero-rise text-xs font-semibold uppercase tracking-widest text-primary">
      {i18n.messages.features.eyebrow}
    </p>
    <h1 class="hero-rise mt-2 text-3xl font-bold tracking-tight sm:text-5xl leading-tight">
      {i18n.messages.features.title}
    </h1>
    <p class="hero-rise mt-4 max-w-2xl text-base text-muted-foreground sm:text-lg leading-relaxed">
      {i18n.messages.features.subtitle}
    </p>
  </div>
</section>

<!-- 4 Protection Pillars -->
<section class="mx-auto max-w-6xl px-4 py-12 sm:px-6">
  <div use:reveal class="max-w-2xl">
    <h2 class="text-2xl font-bold tracking-tight sm:text-3xl">
      {i18n.messages.features.protectsTitle}
    </h2>
    <p class="mt-2 text-sm text-muted-foreground sm:text-base leading-relaxed">
      {i18n.messages.features.protectsSubtitle}
    </p>
  </div>

  <div class="mt-8 grid gap-5 md:grid-cols-2">
    {#each i18n.messages.features.pillars as pillar, i (pillar.title)}
      {@const Icon = pillarIcons[i] ?? ShieldCheck}
      <div
        use:reveal={{ delay: i * 60 }}
        class="rounded-xl border border-border bg-card/80 p-6 backdrop-blur-sm"
      >
        <span class="inline-flex size-10 items-center justify-center rounded-lg bg-primary/10 text-primary">
          <Icon class="size-5" />
        </span>
        <h3 class="mt-4 text-lg font-semibold text-foreground">{pillar.title}</h3>
        <p class="mt-2 text-sm text-muted-foreground leading-relaxed">{pillar.body}</p>
        <p class="mt-3 rounded-md border border-border/80 bg-muted/50 px-3 py-2 text-xs text-foreground/85 leading-relaxed">
          {pillar.example}
        </p>
      </div>
    {/each}
  </div>
</section>

<!-- Honest Early-Development & Scope Callout -->
<section class="mx-auto max-w-6xl px-4 py-10 sm:px-6">
  <div
    use:reveal
    class="rounded-xl border border-amber-500/35 bg-amber-500/8 p-6 sm:p-8"
  >
    <div class="flex items-start gap-3">
      <AlertTriangle class="mt-0.5 size-5 shrink-0 text-amber-600 dark:text-amber-400" />
      <div class="space-y-3">
        <h2 class="text-lg font-semibold text-foreground">
          {i18n.messages.features.honestyTitle}
        </h2>
        <p class="max-w-3xl text-sm text-foreground/90 leading-relaxed">
          {i18n.messages.features.honestyBody}
        </p>
        <ul class="grid gap-2 pt-1 sm:grid-cols-2">
          {#each i18n.messages.features.honestyLimits as limit (limit)}
            <li class="flex items-start gap-2 text-xs text-muted-foreground sm:text-sm">
              <span class="mt-1.5 size-1.5 shrink-0 rounded-full bg-amber-500"></span>
              <span>{limit}</span>
            </li>
          {/each}
        </ul>
      </div>
    </div>
  </div>
</section>

<!-- 6 Everyday Highlights -->
<section class="mx-auto max-w-6xl px-4 py-14 sm:px-6">
  <div use:reveal class="max-w-2xl">
    <h2 class="text-2xl font-bold tracking-tight sm:text-3xl">
      {i18n.messages.features.builtInTitle}
    </h2>
    <p class="mt-2 text-sm text-muted-foreground sm:text-base leading-relaxed">
      {i18n.messages.features.builtInSubtitle}
    </p>
  </div>

  <div class="mt-8 grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
    {#each i18n.messages.features.highlights as item, i (item.title)}
      {@const Icon = highlightIcons[i] ?? ShieldCheck}
      <div
        use:reveal={{ delay: (i % 3) * 60 }}
        class="rounded-xl border border-border bg-card/80 p-6 backdrop-blur-sm"
      >
        <span class="inline-flex size-9 items-center justify-center rounded-lg bg-primary/10 text-primary">
          <Icon class="size-4" />
        </span>
        <h3 class="mt-4 text-base font-semibold text-foreground">{item.title}</h3>
        <p class="mt-1.5 text-sm text-muted-foreground leading-relaxed">{item.body}</p>
      </div>
    {/each}
  </div>

  <div class="mt-12">
    <AppWindowFrame
      screenshot="diagnostics"
      alt={i18n.messages.features.diagnosticsShot.alt}
      caption={i18n.messages.features.diagnosticsShot.caption}
      windowTitle={i18n.messages.features.diagnosticsShot.windowTitle}
      parallaxSpeed={0.03}
      {onZoom}
    />
  </div>
</section>

<!-- Supported Platforms Table -->
<section class="mx-auto max-w-6xl px-4 py-12 sm:px-6">
  <div use:reveal class="max-w-2xl">
    <h2 class="text-2xl font-bold tracking-tight sm:text-3xl">
      {i18n.messages.features.platformsTitle}
    </h2>
    <p class="mt-2 text-sm text-muted-foreground sm:text-base leading-relaxed">
      {i18n.messages.features.platformsSubtitle}
    </p>
  </div>

  <div use:reveal class="mt-6 overflow-hidden rounded-xl border border-border bg-card/85 backdrop-blur-sm">
    <div class="overflow-x-auto">
      <table class="w-full min-w-[640px] border-collapse text-left text-sm">
        <thead>
          <tr class="border-b border-border bg-muted/50 text-xs font-semibold uppercase tracking-wider text-muted-foreground">
            <th class="px-5 py-3.5">{i18n.messages.features.tableHeaders.platform}</th>
            <th class="px-5 py-3.5">{i18n.messages.features.tableHeaders.engine}</th>
            <th class="px-5 py-3.5">{i18n.messages.features.tableHeaders.launchers}</th>
            <th class="px-5 py-3.5">{i18n.messages.features.tableHeaders.notes}</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-border">
          {#each i18n.messages.features.platforms as row (row.name)}
            <tr class="transition-colors hover:bg-accent/40">
              <td class="px-5 py-4 font-medium text-foreground">{row.name}</td>
              <td class="px-5 py-4 font-mono text-xs text-muted-foreground">{row.engine}</td>
              <td class="px-5 py-4 text-xs text-muted-foreground">{row.launchers}</td>
              <td class="px-5 py-4 text-xs text-muted-foreground leading-relaxed">{row.notes}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    <p class="border-t border-border bg-muted/30 px-5 py-3 text-xs text-muted-foreground">
      {i18n.messages.features.noWindowsNote}
    </p>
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
      <h2 class="text-2xl font-bold tracking-tight">{i18n.messages.features.nextTitle}</h2>
      <p class="text-sm text-muted-foreground sm:text-base leading-relaxed">
        {i18n.messages.features.nextBody}
      </p>
    </div>
    <a
      href="/download"
      onclick={(e) => {
        e.preventDefault();
        router.navigate('download');
      }}
      class="inline-flex min-h-11 shrink-0 items-center justify-center gap-2 rounded-md bg-primary px-5 py-2.5 text-sm font-medium text-primary-foreground transition-opacity hover:opacity-90"
    >
      {i18n.messages.features.nextCta}
      <ArrowRight class="size-4 rtl:rotate-180" />
    </a>
  </div>
</section>
