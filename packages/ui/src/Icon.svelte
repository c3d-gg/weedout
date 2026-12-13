<script lang="ts">
  const paths = {
    close: 'M5 5l14 14M19 5 5 19',
    info: 'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M12 11v5m0-9v.5',
  };
  let { name }: { name: keyof typeof paths } = $props();
</script>

<svg class="size-4 shrink-0" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.8"
  stroke-linecap="round" stroke-linejoin="round" fill="none" aria-hidden="true">
  <path d={paths[name]} />
</svg>
