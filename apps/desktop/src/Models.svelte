<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { Channel, invoke } from '@tauri-apps/api/core';
  import { Button, Dialog } from '@weedout/ui';
  import Reference from './Reference.svelte';

  let { model = $bindable('lite'), matteOnly = false }: { model?: string; matteOnly?: boolean } = $props();
  let selector = $state<HTMLSelectElement>();
  let action = $state<HTMLButtonElement>();
  let matte = $state(untrack(() => matteOnly));
  let checkId = 0;
  let source = $state('');
  let size = $state(0);
  let status = $state('');
  let digest = $state('');
  let external = $state(false);
  let running = $state(false);
  let received = $state(0);
  let error = $state('');

  async function check(failure = '') {
    if (running) return;
    const id = ++checkId;
    status = source = error = '';
    external = false;
    try {
      const info = await invoke<[string, number, string, boolean, string]>('model_status', { model: matte ? 'matte' : model });
      if (id !== checkId) return;
      [source, size, status, external, digest] = info;
      error = failure;
    } catch {
      if (id === checkId) error = 'Could not check the model. Try again.';
    }
  }

  async function download() {
    error = '';
    received = 0;
    running = true;
    const progress = new Channel<number>();
    progress.onmessage = bytes => received = bytes;
    await tick();
    const initial = document.activeElement;
    try {
      await invoke('download_model', { progress, model: matte ? 'matte' : model });
      status = 'Verified · SHA-256';
    } catch (reason) {
      error = typeof reason === 'string' ? reason : 'Download interrupted.';
    } finally {
      const restore = initial === document.activeElement;
      running = false;
      if (error) await check(error);
      await tick();
      if (restore) (action ?? selector)?.focus();
    }
  }
</script>

<Dialog title="Models">
  {#snippet trigger()}{matteOnly ? 'Set up ViTMatte' : 'Models'}{/snippet}
  <section {@attach () => { void untrack(check); }} class="mt-4 grid gap-3 text-sm">
    {#if !matteOnly}
    <select bind:this={selector} aria-label="Model" class="w-full rounded border border-line bg-panel p-2" disabled={running}
      onchange={event => { matte = event.currentTarget.value === 'matte'; if (!matte) model = event.currentTarget.value; void check(); }}>
      <option selected={!matte && model === 'lite'} value="lite">BiRefNet General Lite</option>
      <option selected={!matte && model === 'general'} value="general">BiRefNet General</option>
      <option selected={!matte && model === 'portrait'} value="portrait">BiRefNet Portrait</option>
      <option selected={matte} value="matte">ViTMatte · Optional</option>
    </select>
    <p>Next background removal · <span class="capitalize">{model}</span></p>
    {:else}
      <h3>ViTMatte</h3>
    {/if}
    {#if source}
      <p class="break-all text-xs text-muted">{source}</p>
      <p class="break-all text-xs text-muted">SHA-256 · {digest}</p>
      <p>{size.toLocaleString('en-US')} bytes · {matte ? 'Fine edge refinement' : model === 'portrait' ? 'People and headshots' : 'Local background removal'}</p>
      {#if matte}
        <p>rembg’s <Reference name="ViTMatte export" /> uses a fixed 1024 × 1024 input.
          The <Reference name="checkpoint card" /> lists Apache-2.0.
          <Reference name="Distinctions-646" /> describes academic, noncommercial dataset access.</p>
      {:else}
        <p>See the <Reference name="rembg upload" /> and the author’s <Reference name="BiRefNet v1" />.
          Coverage of this export under the code’s MIT license is unconfirmed. Review <Reference name="DIS5K terms" />.</p>
      {/if}
      <p>ONNX weight rights remain under review. Check permission for your intended use, including commercial use, before downloading.</p>
    {/if}
    {#if running}
      <progress aria-label="Model download" class="w-full" value={received} max={size}></progress>
      <p role="status">{received === size ? 'Verifying SHA-256…' : `Downloading · ${Math.floor(100 * received / size)}%`}</p>
      <Button disabled={received === size} onclick={() => invoke('cancel_model')}>Cancel</Button>
    {:else}
      {#if error && !status}
        <Button onclick={() => { selector?.focus(); void check(); }}>Retry</Button>
      {:else}
        <p role="status">{status || 'Checking local model…'}</p>
      {/if}
      {#if external}
        <p>Using WEEDOUT_WEIGHTS. Clear it and restart to download here.</p>
      {:else if status && !status.startsWith('Verified')}
        <Button bind:ref={action} onclick={download}>{error ? 'Retry' : status.startsWith('Invalid') ? 'Repair' : 'Download'}</Button>
      {/if}
    {/if}
    {#if error}<p role="alert" class="text-error">{error}</p>{/if}
  </section>
</Dialog>
