<script lang="ts">
  import { onMount } from 'svelte';

  interface WaveGridOptions {
    tiltDeg?: number;
    fog?: number;
    angleDeg?: number;
    density?: number;
    frequency?: number;
    speed?: number;
    cols?: number;
    rows?: number;
    spacing?: number;
    camDist?: number;
    focalScale?: number;
    maxAlphaDark?: number;
    maxAlphaLight?: number;
    crestMix?: number;
    hoverMix?: number;
    swellScale?: number;
  }

  interface Props extends WaveGridOptions {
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
    class: className = '',
  }: Props = $props();

  let canvasEl = $state<HTMLCanvasElement | null>(null);

  onMount(() => {
    const api = (
      globalThis as unknown as {
        __SANDBOX_IT_WAVE_GRID__?: {
          start: (el: HTMLCanvasElement, opts: WaveGridOptions) => () => void;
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
    });
  });
</script>

<canvas
  bind:this={canvasEl}
  data-testid="settings-wave-grid"
  aria-hidden="true"
  class="pointer-events-none absolute inset-0 h-full w-full {className}"
></canvas>
