<script lang="ts">
  import { Button, Dialog } from '@weedout/ui';
  import { Channel, invoke } from '@tauri-apps/api/core';
  import { tick } from 'svelte';
  import Reference from './Reference.svelte';
  let { device = $bindable() }: { device: string } = $props();
  let preload = $state(localStorage.getItem('processing.preload') === 'true');
  $effect(() => localStorage.setItem('processing.preload', String(preload)));

  let action = $state('Checking');
  let total = $state(0);
  let done = $state(0);
  let busy = $state(false);
  let cancelling = $state(false);
  let reviewing = $state(false);
  let setupButton = $state<HTMLButtonElement>();
  let cancelButton = $state<HTMLButtonElement>();
  let error = $state('');
  function checkSupport(_node: HTMLElement) {
    reviewing = false;
    if (busy || action === 'Installed') return;
    action = 'Checking';
    invoke<[string, number]>('nvidia_status')
      .then(status => { [action, total] = status; })
      .catch(() => action = 'Unavailable');
  }

  async function review(show: boolean) {
    reviewing = show;
    await tick();
    (show ? cancelButton : setupButton)?.focus();
  }

  async function acceptAndInstall() {
    if (busy || !reviewing) return;
    reviewing = false;
    busy = true;
    error = '';
    done = 0;
    const progress = new Channel<number>();
    progress.onmessage = bytes => done = bytes;
    try {
      await tick();
      setupButton?.focus();
      await invoke('install_nvidia', { progress, acceptedTerms: true });
      action = 'Installed';
    } catch (reason) {
      error = typeof reason === 'string' ? reason : 'Setup failed. Check disk space and retry.';
    } finally {
      busy = false;
      cancelling = false;
    }
  }

  async function cancelDownload() {
    cancelling = true;
    try {
      await invoke('cancel_nvidia');
    } catch {
      cancelling = false;
      error = 'Could not cancel setup. Try again.';
    }
  }
</script>

<Dialog title="Processing settings">
  {#snippet trigger()}Processing settings{/snippet}
  <div class="mt-4 grid gap-4 text-sm">
    <label class="grid gap-1">Processing device
      <select class="rounded border border-line bg-panel p-2" bind:value={device}>
        <option value="auto">Automatic</option>
        <option value="cpu">CPU only</option>
      </select>
    </label>
    <label><input type="checkbox" bind:checked={preload} /> Preload model at startup</label>
    <p class="text-muted">Automatic tries CUDA first and falls back to CPU. CPU only skips CUDA.</p>
    <div use:checkSupport role="status" class="grid gap-2 border-t border-line pt-3">
      {#if action === 'Checking'}Checking NVIDIA support…
      {:else if action === 'Unavailable'}Optional CUDA setup requires a supported NVIDIA GPU and driver on Windows x64.
      {:else if action === 'Installed'}Verified. Restart Weedout with Automatic selected to use CUDA.
      {:else if action === 'Verify'}NVIDIA libraries verified. Use Automatic to try CUDA.
      {:else}
        <p>Optional NVIDIA and ONNX Runtime packages from PyPI · up to {Math.ceil(total / 1e6)} MB. Allow 5 GB of free space.</p>
        {#if busy}
          <progress class="w-full" value={done} max={total} aria-label="NVIDIA setup"></progress>
          Downloading and verifying · {Math.floor(done / 1e6)} of {Math.ceil(total / 1e6)} MB
          <Button variant="ghost" disabled={cancelling} onclick={cancelDownload}>
            {cancelling ? 'Cancelling…' : 'Cancel download'}
          </Button>
        {/if}
        {#if reviewing}
          <p>Review both NVIDIA agreements before downloading, installing or using CUDA 12.9 and cuDNN 9.29, including their supplements.</p>
          <Reference name="CUDA agreement" />
          <Reference name="cuDNN agreement" />
          <p>By choosing “Accept both and download” you agree to both licenses. Cancel to keep using CPU without downloading.</p>
          <Button variant="ghost" bind:ref={cancelButton} onclick={() => review(false)}>Cancel</Button>
          <Button onclick={acceptAndInstall}>Accept both and download</Button>
        {:else}
          <Button bind:ref={setupButton} onclick={() => !busy && review(true)} aria-disabled={busy} aria-busy={busy}>
            {busy ? 'Installing…' : error ? 'Retry NVIDIA setup' : action + ' NVIDIA acceleration'}
          </Button>
        {/if}
      {/if}
    </div>
    {#if error}<p role="alert" class="text-error">{error}</p>{/if}
  </div>
</Dialog>
