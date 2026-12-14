<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { Button } from '@weedout/ui';

  let { photoId, result, busy = $bindable(false) }: {
    photoId: number; result: string; busy?: boolean;
  } = $props();
  let mode = $state('transparent');
  let color = $state('#ffffff');
  const output = $derived({ result, background: mode === 'solid' ? color : null });
  let feedback = $state.raw<{ output: typeof output; message?: string; error?: string }>();
  const current = $derived(feedback?.output === output ? feedback : undefined);

  async function run(copy: boolean) {
    if (busy) return;
    busy = true;
    const request = output;
    feedback = { output: request, message: copy ? 'Copying…' : 'Saving PNG…' };
    const hex = request.background;
    const background = hex
      ? [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16))
      : null;
    try {
      let message = await invoke<string>('export_photo', { photoId, copy, background });
      if (copy) message += ' Clipboard copies are temporary. Choose Save PNG to keep a file.';
      feedback = { output: request, message };
    } catch (reason) {
      feedback = { output: request, error: typeof reason === 'string' ? reason : 'Export failed. Try again.' };
    } finally {
      busy = false;
    }
  }
</script>

<section class="grid justify-items-center gap-2 text-sm" aria-label="Export">
  <div class="flex flex-wrap items-center justify-center gap-2">
    <img src={result} alt="PNG preview" class="max-h-16 max-w-20 rounded-md"
      style:background={output.background ?? 'conic-gradient(#34363c 25%, #50525a 0 50%, #34363c 0 75%, #50525a 0) 0 0 / 12px 12px'} />
    <select aria-label="Export background" class="rounded border border-line bg-panel p-2" disabled={busy} bind:value={mode}>
      <option value="transparent">Transparent</option>
      <option value="solid">Solid color</option>
    </select>
    {#if mode === 'solid'}
      <input type="color" aria-label="Background color" disabled={busy} bind:value={color} />
    {/if}
  </div>
  <div class="flex flex-wrap justify-center gap-2">
    <Button aria-keyshortcuts="Control+S" title="Save PNG (Ctrl+S)" aria-disabled={busy} onclick={() => run(false)}>Save PNG</Button>
    <Button variant="ghost" aria-disabled={busy} onclick={() => run(true)}>Copy image</Button>
  </div>
  <p role="status" class="text-center text-xs text-muted"><span class:complete={!busy && !!current?.message}>{current?.message ?? ''}</span></p>
  {#if current?.error}<p role="alert" class="text-center text-error">{current.error}</p>{/if}
</section>
