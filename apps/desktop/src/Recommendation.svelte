<script module lang="ts">
  export type Advice = [id: string, threads: number, memory: number | null, eligible: boolean];
</script>

<script lang="ts">
  let { advice, device, label }: { advice?: Advice | null; device: string; label: string } = $props();
</script>

{#if advice}
  <p><strong>Recommended · {label}</strong> · {advice[0] === 'general' ? 'Enough memory and processing power for General.' : 'Light uses less memory and processing power.'}</p>
  <p class="text-xs text-muted">{advice[1] || 'Unknown'} threads · {advice[2] === null ? 'Memory unknown' : advice[2] + ' GiB RAM'} ·
    {device === 'cpu' ? 'CPU only' : advice[3] ? 'NVIDIA eligible · CUDA unconfirmed' : 'No eligible GPU detected'}.
    The processing result shows which device actually ran.</p>
{:else if advice === null}
  <p role="status">Hardware check failed. Rescan to retry the recommendation.</p>
{/if}
