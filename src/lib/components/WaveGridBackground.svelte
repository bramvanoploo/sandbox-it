<script lang="ts">
  import { onMount } from 'svelte';

  interface Props {
    tiltDeg?: number;
    fog?: number;
    angleDeg?: number;
    density?: number;
    frequency?: number;
    speed?: number;
    maxAlphaDark?: number;
    maxAlphaLight?: number;
    crestMix?: number;
    hoverMix?: number;
    swellScale?: number;
    staticMode?: boolean;
    class?: string;
  }

  let {
    tiltDeg = 50,
    fog = 0.2,
    angleDeg = 25,
    density = 1.2,
    frequency = 1.6,
    speed = 0.2,
    maxAlphaDark = 0.16,
    maxAlphaLight = 0.13,
    crestMix = 0.16,
    hoverMix = 0.35,
    swellScale = 0.55,
    staticMode = false,
    class: className = '',
  }: Props = $props();

  let canvasEl = $state<HTMLCanvasElement | null>(null);

  onMount(() => {
    const api = (
      globalThis as unknown as {
        __SANDBOX_IT_WAVE_GRID__?: {
          start: (el: HTMLCanvasElement, opts: Omit<Props, 'class'>) => () => void;
        };
      }
    ).__SANDBOX_IT_WAVE_GRID__;
    if (!canvasEl || !api) return;
    return api.start(canvasEl, {
      tiltDeg,
      fog,
      angleDeg,
      density,
      frequency,
      speed,
      maxAlphaDark,
      maxAlphaLight,
      crestMix,
      hoverMix,
      swellScale,
      staticMode,
    });
  });
</script>

<canvas
  bind:this={canvasEl}
  data-testid="settings-wave-grid"
  aria-hidden="true"
  class="pointer-events-none absolute inset-0 h-full w-full {className}"
></canvas>
