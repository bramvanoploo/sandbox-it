<script lang="ts">
  interface Props {
    /** Number of changed fields, appended as "· N" when given. */
    count?: number;
    title?: string;
  }
  let { count, title }: Props = $props();
</script>

<span
  class="rounded bg-amber-500/15 px-1.5 py-0.5 text-[10px] font-medium text-amber-600 dark:text-amber-400"
  title={title}
>
  Modified{count !== undefined ? ` · ${count}` : ''}
</span>