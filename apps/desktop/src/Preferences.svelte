<script lang="ts">
  import { Dialog } from '@weedout/ui';
  import Acceleration from './Acceleration.svelte';
  let { device = $bindable() }: { device: string } = $props();
  let preload = $state(localStorage.getItem('processing.preload') === 'true');
  $effect(() => localStorage.setItem('processing.preload', String(preload)));
</script>

<Dialog title="Processing settings">
  {#snippet trigger()}<span aria-hidden="true" class="text-xl">⚙</span><span class="sr-only">Processing settings</span><span aria-hidden="true">Settings</span>{/snippet}
  <div class="mt-4 grid gap-4 text-sm">
    <label class="grid gap-1">Processing device
      <select class="rounded border border-line bg-panel p-2" bind:value={device}>
        <option value="auto">Automatic</option>
        <option value="cpu">CPU only</option>
      </select>
    </label>
    <label><input type="checkbox" bind:checked={preload} /> Preload model at startup</label>
    <p class="text-muted">Automatic tries CUDA first and falls back to CPU. CPU only skips CUDA.</p>
    <Acceleration />
  </div>
</Dialog>
