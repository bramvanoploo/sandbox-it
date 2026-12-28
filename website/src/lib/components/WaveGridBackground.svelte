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
    fog = 0.22,
    angleDeg = 22,
    density = 1.05,
    frequency = 1.35,
    speed = 0.35,
    maxAlphaDark = 0.14,
    maxAlphaLight = 0.11,
    crestMix = 0.14,
    hoverMix = 0.45,
    swellScale = 0.65,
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
  aria-hidden="true"
  class="pointer-events-none fixed inset-0 h-full w-full {className}"
></canvas>
