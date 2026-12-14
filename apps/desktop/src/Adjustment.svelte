<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';

  let { label, hint, value, unit, ...input }: HTMLInputAttributes & {
    label: string; hint: string; value: number; unit: 'px' | '%';
  } = $props();
  const description = $props.id();
  const formatted = $derived(value + (unit === '%' ? '%' : ' px'));
</script>

<label class="grid min-w-0 gap-1 text-left text-xs">
  <span class="flex justify-between font-semibold">
    {label}<span class="text-lavender tabular-nums">{formatted}</span>
  </span>
  <span id={description} class="text-muted">{hint}</span>
  <input {...input} class="w-full min-w-0 accent-lavender" type="range" {value}
    aria-label={label} aria-describedby={description}
    aria-valuetext={input['aria-valuetext'] ?? formatted} />
</label>
