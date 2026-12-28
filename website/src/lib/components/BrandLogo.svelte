<script lang="ts">
  interface Props {
    variant?: 'mark' | 'horizontal' | 'stacked';
    size?: number;
    animated?: boolean;
    mono?: boolean;
    class?: string;
  }

  let {
    variant = 'mark',
    size = 24,
    animated = false,
    mono = false,
    class: className = '',
  }: Props = $props();

  const small = $derived(size <= 24);
  const strokeWidth = $derived(small ? 4.8 : 3.9);
  const cubeFill = $derived(mono ? 'currentColor' : 'var(--primary)');
  const textSizeClass = $derived(
    variant === 'stacked' ? 'text-xl' : size >= 28 ? 'text-base' : 'text-sm',
  );
</script>

<span
  class="inline-flex shrink-0 select-none {variant === 'stacked'
    ? 'flex-col items-center gap-3'
    : 'items-center gap-2'} {className}"
>
  <svg
    width={size}
    height={size}
    viewBox="0 0 64 64"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    aria-hidden="true"
    class="shrink-0"
  >
    {#if animated}
      <polygon
        points="32,7 53.65,19.5 53.65,44.5 32,57 10.35,44.5 10.35,19.5"
        stroke="currentColor"
        stroke-opacity="0.2"
        stroke-width={strokeWidth}
        stroke-linejoin="round"
      />
      <polygon
        class="brand-vault-trace"
        points="32,7 53.65,19.5 53.65,44.5 32,57 10.35,44.5 10.35,19.5"
        stroke="currentColor"
        stroke-width={strokeWidth}
        stroke-linejoin="round"
        stroke-linecap="round"
      />
    {:else}
      <polygon
        points="32,7 53.65,19.5 53.65,44.5 32,57 10.35,44.5 10.35,19.5"
        stroke="currentColor"
        stroke-width={strokeWidth}
        stroke-linejoin="round"
      />
    {/if}

    {#if !small}
      <path
        d="M32 7V19.5M53.65 44.5L42.8 38.25M10.35 44.5L21.2 38.25"
        stroke="currentColor"
        stroke-opacity="0.28"
        stroke-width="2.1"
        stroke-linecap="round"
      />
    {/if}

    {#if small}
      <polygon
        points="32,19.5 42.8,25.75 42.8,38.25 32,44.5 21.2,38.25 21.2,25.75"
        fill={cubeFill}
      />
    {:else}
      <g class={animated ? 'brand-vault-cube' : ''}>
        <polygon points="32,19.5 42.8,25.75 32,32 21.2,25.75" fill={cubeFill} fill-opacity="0.9" />
        <polygon points="21.2,25.75 32,32 32,44.5 21.2,38.25" fill={cubeFill} fill-opacity="0.6" />
        <polygon points="42.8,25.75 32,32 32,44.5 42.8,38.25" fill={cubeFill} />
      </g>
    {/if}
  </svg>

  {#if variant !== 'mark'}
    <span dir="ltr" class="{textSizeClass} font-semibold tracking-tight leading-none truncate">Sandbox<span
        class={mono ? '' : 'text-primary'}>-</span>It</span>
  {/if}
</span>

<style>
  @keyframes brand-vault-orbit {
    0% {
      stroke-dashoffset: 155;
    }
    48% {
      stroke-dashoffset: 0;
    }
    84% {
      stroke-dashoffset: 0;
    }
    100% {
      stroke-dashoffset: -155;
    }
  }
  @keyframes brand-vault-float {
    0%,
    100% {
      transform: translateY(1.2px) scale(0.98);
    }
    50% {
      transform: translateY(-2.4px) scale(1.02);
    }
  }
  .brand-vault-trace {
    stroke-dasharray: 155;
    animation: brand-vault-orbit 2.8s cubic-bezier(0.45, 0, 0.2, 1) infinite;
  }
  .brand-vault-cube {
    transform-origin: 32px 32px;
    animation: brand-vault-float 2.8s ease-in-out infinite;
  }
  @media (prefers-reduced-motion: reduce) {
    .brand-vault-trace {
      animation: none;
      stroke-dashoffset: 0;
    }
    .brand-vault-cube {
      animation: none;
      transform: none;
    }
  }
</style>
