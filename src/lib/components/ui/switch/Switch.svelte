<script lang="ts">
  import { cn } from '$lib/utils';

  interface Props {
    checked?: boolean;
    disabled?: boolean;
    id?: string;
    'aria-label'?: string;
    title?: string;
    class?: string;
    onchange?: (checked: boolean) => void;
  }

  let {
    checked = $bindable(false),
    disabled = false,
    id,
    'aria-label': ariaLabel,
    title,
    class: className = '',
    onchange,
  }: Props = $props();

  function toggle() {
    if (disabled) return;
    checked = !checked;
    onchange?.(checked);
  }
</script>

<button
  {id}
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={ariaLabel}
  title={title}
  {disabled}
  onclick={toggle}
  class={cn(
    'relative inline-flex h-5 w-9 shrink-0 items-center rounded-full border border-transparent transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50 cursor-pointer',
    checked ? 'bg-primary' : 'bg-input',
    className,
  )}
>
  <span
    class={cn(
      'pointer-events-none block size-4 rounded-full bg-background shadow-xs transition-transform duration-150',
      checked ? 'translate-x-4' : 'translate-x-0.5',
    )}
  ></span>
</button>
