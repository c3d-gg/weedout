<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { Button } from '@weedout/ui';

  let { photoId, busy = $bindable(false) }: { photoId: number; busy?: boolean } = $props();
  let mode = $state('transparent');
  let color = $state('#ffffff');
  let message = $state('');
  let error = $state('');

  async function run(copy: boolean) {
    if (busy) return;
    busy = true;
    message = copy ? 'Copying…' : 'Saving PNG…';
    error = '';
    const background = mode === 'solid'
      ? [1, 3, 5].map(i => parseInt(color.slice(i, i + 2), 16))
      : null;
    try {
      message = await invoke<string>('export_photo', { photoId, copy, background });
      if (copy) message += ' Clipboard copies are temporary. Choose Save PNG to keep a file.';
    } catch (reason) {
      message = '';
      error = typeof reason === 'string' ? reason : 'Export failed. Try again.';
    } finally {
      busy = false;
    }
  }
</script>

<section class="grid justify-items-center gap-1 text-sm" aria-label="Export">
  <div class="flex flex-wrap items-center justify-center gap-2">
    <select aria-label="Export background" class="rounded border border-line bg-panel p-2" disabled={busy} bind:value={mode}>
      <option value="transparent">Transparent</option>
      <option value="solid">Solid color</option>
    </select>
    {#if mode === 'solid'}
      <input type="color" aria-label="Background color" disabled={busy} bind:value={color} />
    {/if}
    <Button aria-keyshortcuts="Control+S" title="Save PNG (Ctrl+S)" aria-disabled={busy} onclick={() => run(false)}>Save PNG</Button>
    <Button variant="ghost" aria-disabled={busy} onclick={() => run(true)}>Copy image</Button>
  </div>
  <p role="status" class="text-xs text-muted"><span class:complete={!busy && !!message}>{message}</span></p>
  {#if error}<p role="alert" class="text-center text-error">{error}</p>{/if}
</section>
