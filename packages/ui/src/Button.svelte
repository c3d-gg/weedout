<script lang="ts">
  import type { HTMLButtonAttributes } from 'svelte/elements';

  let {
    class: className, variant = 'default', type = 'button', disabled, ref = $bindable(), children, ...restProps
  }: HTMLButtonAttributes & { ref?: HTMLButtonElement; variant?: 'default' | 'ghost' } = $props();
</script>

<button
  bind:this={ref}
  data-slot="button"
  class={['control inline-flex items-center justify-center gap-2 rounded-lg px-3 py-2 text-sm font-semibold select-none', variant, className]}
  {type}
  {disabled}
  {...restProps}
>
  {@render children?.()}
</button>
