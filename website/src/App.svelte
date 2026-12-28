<script lang="ts">
  import { onMount } from 'svelte';
  import SiteFooter from './lib/components/SiteFooter.svelte';
  import SiteHeader from './lib/components/SiteHeader.svelte';
  import EarlyDevBanner from './lib/components/EarlyDevBanner.svelte';
  import WaveGridBackground from './lib/components/WaveGridBackground.svelte';
  import ScreenshotLightbox from './lib/components/ScreenshotLightbox.svelte';
  import SplashReplayOverlay from './lib/components/SplashReplayOverlay.svelte';
  import HomePage from './pages/HomePage.svelte';
  import WalkthroughPage from './pages/WalkthroughPage.svelte';
  import FeaturesPage from './pages/FeaturesPage.svelte';
  import DownloadPage from './pages/DownloadPage.svelte';
  import { i18n } from './lib/i18n/index.svelte';
  import { router } from './lib/router.svelte';
  import { dismissWebsiteSplash } from './lib/splash';
  import { theme } from './lib/theme.svelte';

  let splashActive = $state(
    typeof document !== 'undefined' && Boolean(document.getElementById('app-splash')),
  );
  let replayingIntro = $state(false);
  let lightbox = $state<{ src: string; alt: string; caption?: string } | null>(null);

  function openLightbox(src: string, alt: string, caption?: string) {
    lightbox = { src, alt, caption };
  }

  // Keep document title synchronized when either route or active locale changes.
  $effect(() => {
    void i18n.locale;
    void router.current;
    router.syncTitle();
  });

  onMount(() => {
    theme.init();
    router.init();
    void i18n.init().finally(() => {
      dismissWebsiteSplash(() => {
        splashActive = false;
      });
    });
  });
</script>

{#if !splashActive && !replayingIntro}
  <WaveGridBackground />
{/if}

<div class="relative z-10 flex min-h-screen flex-col">
  <SiteHeader />
  <EarlyDevBanner />

  <main id="main-content" class="flex-1">
    {#if router.current === 'home'}
      <HomePage onZoom={openLightbox} />
    {:else if router.current === 'walkthrough'}
      <WalkthroughPage onZoom={openLightbox} />
    {:else if router.current === 'features'}
      <FeaturesPage onZoom={openLightbox} />
    {:else}
      <DownloadPage />
    {/if}
  </main>

  <SiteFooter onReplayIntro={() => (replayingIntro = true)} />
</div>

{#if lightbox}
  <ScreenshotLightbox
    src={lightbox.src}
    alt={lightbox.alt}
    caption={lightbox.caption}
    onClose={() => (lightbox = null)}
  />
{/if}

{#if replayingIntro}
  <SplashReplayOverlay onDone={() => (replayingIntro = false)} />
{/if}
