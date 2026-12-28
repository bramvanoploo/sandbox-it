<script lang="ts">
  import { onMount } from 'svelte';
  import { Download, ExternalLink, Info, ShieldCheck, Terminal } from '@lucide/svelte';
  import { releaseInfo } from 'virtual:release-info';
  import { i18n } from '../lib/i18n/index.svelte';
  import { reveal } from '../lib/motion';

  type PlatformId = 'linux' | 'macos' | 'wsl2';
  let platform = $state<PlatformId>('linux');

  let tabButtons = $state<Array<HTMLButtonElement | null>>([]);
  const platformIds: PlatformId[] = ['linux', 'macos', 'wsl2'];

  function detectPlatform(): PlatformId {
    if (typeof navigator === 'undefined') return 'linux';
    const ua = navigator.userAgent.toLowerCase();
    if (ua.includes('macintosh') || ua.includes('mac os x')) return 'macos';
    if (ua.includes('windows')) return 'wsl2';
    return 'linux';
  }

  function handleTabKeydown(e: KeyboardEvent, index: number) {
    let next = -1;
    if (e.key === 'ArrowRight') next = (index + 1) % platformIds.length;
    else if (e.key === 'ArrowLeft') next = (index - 1 + platformIds.length) % platformIds.length;
    else if (e.key === 'Home') next = 0;
    else if (e.key === 'End') next = platformIds.length - 1;
    if (next === -1) return;
    e.preventDefault();
    platform = platformIds[next];
    tabButtons[next]?.focus();
  }

  onMount(() => {
    platform = detectPlatform();
  });
</script>

<!-- Header -->
<section class="mx-auto max-w-6xl px-4 pt-12 pb-10 sm:px-6 sm:pt-16">
  <div class="max-w-3xl">
    <p class="hero-rise text-xs font-semibold uppercase tracking-widest text-primary">
      {i18n.messages.download.eyebrow}
    </p>
    <h1 class="hero-rise mt-2 text-3xl font-bold tracking-tight sm:text-5xl leading-tight">
      {i18n.t(i18n.messages.download.title, { version: releaseInfo.version })}
    </h1>
    <p class="hero-rise mt-4 max-w-2xl text-base text-muted-foreground sm:text-lg leading-relaxed">
      {i18n.messages.download.subtitle}
    </p>

    <div class="hero-rise mt-6 flex flex-wrap items-center gap-3 text-xs">
      <span class="inline-flex items-center gap-1.5 rounded-full border border-border bg-card/80 px-3 py-1 font-medium tabular-nums text-foreground">
        <ShieldCheck class="size-3.5 text-primary" />
        {i18n.t(i18n.messages.download.releaseBadge, { version: releaseInfo.version })}
      </span>
      <span class="rounded-full border border-border bg-card/80 px-3 py-1 text-muted-foreground">
        {i18n.messages.download.licenseBadge}
      </span>
      <a
        href={releaseInfo.releaseUrl}
        target="_blank"
        rel="noopener noreferrer"
        class="inline-flex items-center gap-1 text-primary hover:underline"
      >
        {i18n.messages.download.releaseNotesLink}
        <ExternalLink class="size-3" />
      </a>
    </div>
  </div>
</section>

<!-- Platform Tabs -->
<section class="mx-auto max-w-6xl px-4 pb-12 sm:px-6">
  <div
    role="tablist"
    aria-label={i18n.messages.download.tablistAria}
    class="inline-flex rounded-lg border border-border bg-card/80 p-1 backdrop-blur-sm"
  >
    {#each platformIds as id, idx (id)}
      {@const selected = platform === id}
      <button
        bind:this={tabButtons[idx]}
        id={`dl-tab-${id}`}
        type="button"
        role="tab"
        aria-selected={selected}
        aria-controls={`dl-panel-${id}`}
        tabindex={selected ? 0 : -1}
        onclick={() => (platform = id)}
        onkeydown={(e) => handleTabKeydown(e, idx)}
        class="min-h-10 rounded-md px-4 py-2 text-sm font-medium transition-colors cursor-pointer {selected
          ? 'bg-primary text-primary-foreground'
          : 'text-muted-foreground hover:text-foreground'}"
      >
        {i18n.messages.download.tabs[id]}
      </button>
    {/each}
  </div>

  {#key platform}
    <div
      id={`dl-panel-${platform}`}
      role="tabpanel"
      aria-labelledby={`dl-tab-${platform}`}
      class="panel-fade mt-6 space-y-5"
    >
      {#if platform === 'linux'}
        <!-- Recommended AppImage -->
        <div class="rounded-xl border border-primary/40 bg-card/85 p-6 backdrop-blur-sm sm:p-8">
          <div class="flex flex-col justify-between gap-5 sm:flex-row sm:items-center">
            <div class="max-w-xl space-y-2">
              <div class="flex flex-wrap items-center gap-2">
                <h2 class="text-xl font-semibold text-foreground">
                  {i18n.messages.download.linux.appImageTitle}
                </h2>
                <span class="rounded-full bg-primary/12 px-2.5 py-0.5 text-xs font-medium text-primary">
                  {i18n.messages.download.recommendedBadge}
                </span>
              </div>
              <p class="text-sm text-muted-foreground leading-relaxed">
                {i18n.messages.download.linux.appImageBody}
              </p>
              <p class="text-xs text-muted-foreground">
                {i18n.messages.download.linux.appImageMeta}
              </p>
            </div>

            <a
              href={releaseInfo.assets.linuxAppImageX64}
              class="inline-flex min-h-11 shrink-0 items-center justify-center gap-2 rounded-md bg-primary px-5 py-2.5 text-sm font-medium text-primary-foreground transition-opacity hover:opacity-90"
            >
              <Download class="size-4" />
              {i18n.messages.download.linux.appImageButton}
            </a>
          </div>
        </div>

        <!-- .deb & .rpm cards -->
        <div class="grid gap-5 md:grid-cols-2">
          <div class="rounded-xl border border-border bg-card/80 p-6 backdrop-blur-sm">
            <h3 class="text-lg font-semibold text-foreground">
              {i18n.messages.download.linux.debTitle}
            </h3>
            <p class="mt-1.5 text-sm text-muted-foreground leading-relaxed">
              {i18n.messages.download.linux.debBody}
            </p>
            <div class="mt-5 flex flex-wrap gap-2.5">
              <a
                href={releaseInfo.assets.linuxDebX64}
                class="inline-flex min-h-10 items-center gap-1.5 rounded-md border border-border bg-background/80 px-4 py-2 text-sm font-medium text-foreground transition-colors hover:bg-accent"
              >
                <Download class="size-4" />
                {i18n.messages.download.linux.x64Label}
              </a>
              <a
                href={releaseInfo.assets.linuxDebArm64}
                class="inline-flex min-h-10 items-center gap-1.5 rounded-md border border-border bg-background/80 px-4 py-2 text-sm font-medium text-foreground transition-colors hover:bg-accent"
              >
                <Download class="size-4" />
                {i18n.messages.download.linux.arm64Label}
              </a>
            </div>
          </div>

          <div class="rounded-xl border border-border bg-card/80 p-6 backdrop-blur-sm">
            <h3 class="text-lg font-semibold text-foreground">
              {i18n.messages.download.linux.rpmTitle}
            </h3>
            <p class="mt-1.5 text-sm text-muted-foreground leading-relaxed">
              {i18n.messages.download.linux.rpmBody}
            </p>
            <div class="mt-5 flex flex-wrap gap-2.5">
              <a
                href={releaseInfo.assets.linuxRpmX64}
                class="inline-flex min-h-10 items-center gap-1.5 rounded-md border border-border bg-background/80 px-4 py-2 text-sm font-medium text-foreground transition-colors hover:bg-accent"
              >
                <Download class="size-4" />
                {i18n.messages.download.linux.x64Label}
              </a>
              <a
                href={releaseInfo.assets.linuxRpmArm64}
                class="inline-flex min-h-10 items-center gap-1.5 rounded-md border border-border bg-background/80 px-4 py-2 text-sm font-medium text-foreground transition-colors hover:bg-accent"
              >
                <Download class="size-4" />
                {i18n.messages.download.linux.arm64Label}
              </a>
            </div>
          </div>
        </div>

        <div class="flex items-start gap-3 rounded-xl border border-border bg-muted/40 p-5">
          <Terminal class="mt-0.5 size-4 shrink-0 text-primary" />
          <div class="space-y-1 text-sm">
            <p class="font-semibold text-foreground">{i18n.messages.download.linux.depsTitle}</p>
            <p class="text-muted-foreground leading-relaxed">
              {i18n.messages.download.linux.depsBody}
            </p>
          </div>
        </div>
      {:else if platform === 'macos'}
        <div class="rounded-xl border border-primary/40 bg-card/85 p-6 backdrop-blur-sm sm:p-8">
          <div class="flex flex-col justify-between gap-5 sm:flex-row sm:items-center">
            <div class="max-w-xl space-y-2">
              <div class="flex flex-wrap items-center gap-2">
                <h2 class="text-xl font-semibold text-foreground">
                  {i18n.messages.download.macos.dmgTitle}
                </h2>
                <span class="rounded-full bg-primary/12 px-2.5 py-0.5 text-xs font-medium text-primary">
                  {i18n.messages.download.recommendedBadge}
                </span>
              </div>
              <p class="text-sm text-muted-foreground leading-relaxed">
                {i18n.messages.download.macos.dmgBody}
              </p>
              <p class="text-xs text-muted-foreground">
                {i18n.messages.download.macos.dmgMeta}
              </p>
            </div>

            <a
              href={releaseInfo.assets.macosUniversalDmg}
              class="inline-flex min-h-11 shrink-0 items-center justify-center gap-2 rounded-md bg-primary px-5 py-2.5 text-sm font-medium text-primary-foreground transition-opacity hover:opacity-90"
            >
              <Download class="size-4" />
              {i18n.messages.download.macos.dmgButton}
            </a>
          </div>
        </div>

        <div class="flex items-start gap-3 rounded-xl border border-border bg-muted/40 p-5">
          <Info class="mt-0.5 size-4 shrink-0 text-primary" />
          <div class="space-y-1 text-sm">
            <p class="font-semibold text-foreground">{i18n.messages.download.macos.noteTitle}</p>
            <p class="text-muted-foreground leading-relaxed">
              {i18n.messages.download.macos.noteBody}
            </p>
          </div>
        </div>
      {:else}
        <div class="rounded-xl border border-border bg-card/85 p-6 backdrop-blur-sm sm:p-8">
          <h2 class="text-xl font-semibold text-foreground">
            {i18n.messages.download.wsl2.title}
          </h2>
          <p class="mt-2 max-w-2xl text-sm text-muted-foreground leading-relaxed">
            {i18n.messages.download.wsl2.body}
          </p>
          <div class="mt-5 flex flex-wrap gap-2.5">
            <a
              href={releaseInfo.assets.linuxDebX64}
              class="inline-flex min-h-11 items-center gap-2 rounded-md bg-primary px-5 py-2.5 text-sm font-medium text-primary-foreground transition-opacity hover:opacity-90"
            >
              <Download class="size-4" />
              {i18n.messages.download.wsl2.debX64Button}
            </a>
            <a
              href={releaseInfo.assets.linuxDebArm64}
              class="inline-flex min-h-11 items-center gap-2 rounded-md border border-border bg-background/80 px-4 py-2 text-sm font-medium text-foreground transition-colors hover:bg-accent"
            >
              <Download class="size-4" />
              {i18n.messages.download.wsl2.debArm64Button}
            </a>
            <a
              href={releaseInfo.assets.linuxAppImageX64}
              class="inline-flex min-h-11 items-center gap-2 rounded-md border border-border bg-background/80 px-4 py-2 text-sm font-medium text-foreground transition-colors hover:bg-accent"
            >
              <Download class="size-4" />
              {i18n.messages.download.wsl2.appImageButton}
            </a>
          </div>
        </div>

        <div class="flex items-start gap-3 rounded-xl border border-border bg-muted/40 p-5">
          <Info class="mt-0.5 size-4 shrink-0 text-primary" />
          <div class="space-y-1 text-sm">
            <p class="font-semibold text-foreground">{i18n.messages.download.wsl2.noteTitle}</p>
            <p class="text-muted-foreground leading-relaxed">
              {i18n.messages.download.wsl2.noteBody}
            </p>
          </div>
        </div>
      {/if}
    </div>
  {/key}

  <div class="mt-5">
    <a
      href={releaseInfo.releaseUrl}
      target="_blank"
      rel="noopener noreferrer"
      class="inline-flex items-center gap-1.5 text-sm font-medium text-muted-foreground transition-colors hover:text-foreground"
    >
      {i18n.messages.download.allAssetsLink}
      <ExternalLink class="size-3.5" />
    </a>
  </div>
</section>

<!-- First 60 seconds -->
<section class="mx-auto max-w-6xl px-4 py-12 sm:px-6">
  <h2 use:reveal class="text-2xl font-bold tracking-tight sm:text-3xl">
    {i18n.messages.download.firstMinuteTitle}
  </h2>

  <div class="mt-6 grid gap-5 md:grid-cols-3">
    {#each i18n.messages.download.firstMinuteSteps as step, i (step.number)}
      <div
        use:reveal={{ delay: i * 70 }}
        class="rounded-xl border border-border bg-card/80 p-6 backdrop-blur-sm"
      >
        <span
          class="inline-flex size-8 items-center justify-center rounded-full bg-primary/10 text-sm font-semibold tabular-nums text-primary"
        >
          {step.number}
        </span>
        <h3 class="mt-4 text-base font-semibold text-foreground">{step.title}</h3>
        <p class="mt-1.5 text-sm text-muted-foreground leading-relaxed">{step.body}</p>
      </div>
    {/each}
  </div>
</section>

<!-- Helpful Links -->
<section class="mx-auto max-w-6xl px-4 pt-4 pb-8 sm:px-6">
  <div use:reveal class="rounded-xl border border-border bg-card/75 p-6 backdrop-blur-sm">
    <h2 class="text-base font-semibold text-foreground">{i18n.messages.download.linksTitle}</h2>
    <div class="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
      <a
        href="https://github.com/bramvanoploo/sandbox-it"
        target="_blank"
        rel="noopener noreferrer"
        class="flex items-center justify-between rounded-lg border border-border bg-background/70 px-4 py-3 text-sm font-medium text-foreground transition-colors hover:bg-accent"
      >
        <span>{i18n.messages.download.links.github}</span>
        <ExternalLink class="size-3.5 text-muted-foreground" />
      </a>
      <a
        href="https://github.com/bramvanoploo/sandbox-it/blob/main/docs/usage.md"
        target="_blank"
        rel="noopener noreferrer"
        class="flex items-center justify-between rounded-lg border border-border bg-background/70 px-4 py-3 text-sm font-medium text-foreground transition-colors hover:bg-accent"
      >
        <span>{i18n.messages.download.links.usage}</span>
        <ExternalLink class="size-3.5 text-muted-foreground" />
      </a>
      <a
        href="https://github.com/bramvanoploo/sandbox-it/blob/main/docs/architecture.md"
        target="_blank"
        rel="noopener noreferrer"
        class="flex items-center justify-between rounded-lg border border-border bg-background/70 px-4 py-3 text-sm font-medium text-foreground transition-colors hover:bg-accent"
      >
        <span>{i18n.messages.download.links.architecture}</span>
        <ExternalLink class="size-3.5 text-muted-foreground" />
      </a>
      <a
        href="https://github.com/bramvanoploo/sandbox-runtime"
        target="_blank"
        rel="noopener noreferrer"
        class="flex items-center justify-between rounded-lg border border-border bg-background/70 px-4 py-3 text-sm font-medium text-foreground transition-colors hover:bg-accent"
      >
        <span>{i18n.messages.download.links.runtime}</span>
        <ExternalLink class="size-3.5 text-muted-foreground" />
      </a>
    </div>
  </div>
</section>
