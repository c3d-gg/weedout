<script lang="ts">
  import { replacePreview } from './preview';
  import { Button } from '@weedout/ui';
  import { Channel, invoke } from '@tauri-apps/api/core';

  let { model, modelLabel, cpu = $bindable(), photoId, result = $bindable(), running = $bindable(false), disabled = false }:
    { model: string; modelLabel: string; cpu: string; photoId: number; result?: string; running?: boolean; disabled?: boolean } = $props();
  let stages = $state<string[]>([]);
  let error = $state('');

  async function process() {
    if (running || disabled) return;
    running = true;
    error = '';
    stages = [];
    const progress = new Channel<string>();
    progress.onmessage = stage => stages.push(stage);
    try {
      const png = await invoke<ArrayBuffer>('process_photo', { photoId, model, cpu: cpu === 'cpu', progress });
      if (disposed) return;
      if (png.byteLength === 0) {
        stages = [];
        return;
      }
      result = replacePreview(result, png);
    } catch (reason) {
      error = typeof reason === 'string' ? reason : 'Processing failed. Retry the cutout.';
    } finally {
      if (!disposed) running = false;
    }
  }

  let disposed = false;
  $effect(() => () => { disposed = true; });
</script>

<section class="grid justify-items-center gap-2 text-sm" aria-label="Background removal">
  <div class="flex flex-wrap items-center justify-center gap-3">
    <select aria-label="Processing device" class="rounded border border-line bg-panel p-2" disabled={running} bind:value={cpu}>
      <option value="auto">Automatic</option>
      <option value="cpu">CPU only</option>
    </select>
    <span class="text-xs text-muted">Next · {modelLabel}</span>
    <Button aria-disabled={running || disabled} aria-busy={running} onclick={process}>
      {running ? 'Processing…' : error ? 'Retry' : result ? 'Run again' : 'Remove background'}
    </Button>
  </div>
  <div role="status" class="text-center text-xs text-muted">
    {#each stages as stage}<p>{stage}</p>{/each}
    {#if running}{#if !stages.length}Waiting for processor…{/if} <progress aria-label="Processing"></progress>
    {:else if result && !error}<span class="complete">Cutout ready</span>{/if}
  </div>
  {#if error}<p class="text-center text-error" role="alert">{error}</p>{/if}
</section>
