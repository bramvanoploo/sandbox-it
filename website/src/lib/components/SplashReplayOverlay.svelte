<script lang="ts">
  import { onMount } from 'svelte';
  import { releaseInfo } from 'virtual:release-info';
  import { i18n } from '../i18n/index.svelte';

  interface Props {
    onDone: () => void;
  }

  let { onDone }: Props = $props();

  let canvasEl = $state<HTMLCanvasElement | null>(null);

  onMount(() => {
    const api = (
      globalThis as unknown as {
        __SANDBOX_IT_WAVE_GRID__?: {
          start: (el: HTMLCanvasElement, opts?: Record<string, unknown>) => () => void;
        };
      }
    ).__SANDBOX_IT_WAVE_GRID__;

    const stopBg = canvasEl && api ? api.start(canvasEl, {}) : undefined;

    const timer = window.setTimeout(onDone, 4000);
    return () => {
      clearTimeout(timer);
      stopBg?.();
    };
  });

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape' || e.key === 'Enter' || e.key === ' ') {
      onDone();
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div
  id="splash-replay"
  role="dialog"
  aria-modal="true"
  aria-label={i18n.messages.splash.ariaLabel}
  tabindex="-1"
  onclick={onDone}
  onkeydown={handleKeydown}
>
  <canvas
    bind:this={canvasEl}
    aria-hidden="true"
    class="pointer-events-none absolute inset-0 h-full w-full"
  ></canvas>
  <div
    class="relative z-10 flex flex-col items-center justify-center gap-4 rounded-full px-14 py-10"
    style="background: radial-gradient(circle, var(--background) 0%, color-mix(in srgb, var(--background) 88%, transparent) 54%, transparent 82%);"
  >
    <svg
      width="192"
      height="192"
      viewBox="0 0 64 64"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      aria-hidden="true"
    >
      <polygon
        points="32,7 53.65,19.5 53.65,44.5 32,57 10.35,44.5 10.35,19.5"
        stroke="currentColor"
        stroke-opacity="0.2"
        stroke-width="3.9"
        stroke-linejoin="round"
      />
      <polygon
        class="vault-hex-trace"
        points="32,7 53.65,19.5 53.65,44.5 32,57 10.35,44.5 10.35,19.5"
        stroke="currentColor"
        stroke-width="3.9"
        stroke-linejoin="round"
        stroke-linecap="round"
      />
      <path
        d="M32 7V19.5M53.65 44.5L42.8 38.25M10.35 44.5L21.2 38.25"
        stroke="currentColor"
        stroke-opacity="0.28"
        stroke-width="2.1"
        stroke-linecap="round"
      />
      <g class="vault-cube-float">
        <polygon points="32,19.5 42.8,25.75 32,32 21.2,25.75" fill="var(--primary)" fill-opacity="0.9" />
        <polygon points="21.2,25.75 32,32 32,44.5 21.2,38.25" fill="var(--primary)" fill-opacity="0.6" />
        <polygon points="42.8,25.75 32,32 32,44.5 42.8,38.25" fill="var(--primary)" />
      </g>
    </svg>
    <span dir="ltr" class="text-xl font-semibold tracking-tight leading-none select-none">Sandbox<span
        class="text-primary">-</span>It</span>
    <span class="-mt-2.5 text-xs tabular-nums tracking-wide opacity-55 select-none">
      {i18n.t(i18n.messages.common.badgeVersion, { version: releaseInfo.version })}
    </span>
    <span class="splash-caption text-xs opacity-65">{i18n.messages.splash.caption}</span>
    <span
      class="mt-1 max-w-[min(90vw,440px)] rounded-full border border-amber-600/40 bg-amber-500/14 px-3.5 py-1.5 text-center text-xs font-medium leading-snug text-amber-900 dark:border-amber-400/35 dark:text-amber-200"
    >
      {i18n.messages.earlyDev.splashLabel}
    </span>
    <span class="text-[11px] opacity-40">{i18n.messages.splash.skipHint}</span>
  </div>
</div>
