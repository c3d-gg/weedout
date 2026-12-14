<script module lang="ts">
  // One native transfer per window, shared across both dialogs. Consent stays local.
  let action = $state('Checking');
  let total = $state(0);
  let done = $state(0);
  let busy = $state(false);
  let cancelling = $state(false);
  let error = $state('');
  let request = 0;

  export function accelerationBusy() { return busy; }
  export const offlineSetup = $state({ running: false, single: false });
</script>

<script lang="ts">
  import { Button } from '@weedout/ui';
  import { Channel, invoke } from '@tauri-apps/api/core';
  import { untrack, tick } from 'svelte';
  import Reference from './Reference.svelte';
  let { inModels = false }: { inModels?: boolean } = $props();
  let reviewing = $state(false);
  let setupButton = $state<HTMLButtonElement>();
  let cancelButton = $state<HTMLButtonElement>();
  const modelSetup = $derived(offlineSetup.running || offlineSetup.single);
  $effect(() => {
    if (!modelSetup) untrack(checkSupport);
  });

  export function rescan() {
    if (busy || modelSetup) return;
    error = '';
    checkSupport();
  }

  function checkSupport() {
    reviewing = false;
    if (busy) return;
    const id = ++request;
    action = 'Checking';
    invoke<[string, number]>('nvidia_status')
      .then(status => {
        if (id !== request) return;
        [action, total] = status;
        if (action === 'Verify' || action === 'Unavailable') error = '';
      })
      .catch(() => {
        if (id !== request) return;
        action = 'Unknown';
        error = 'Could not check NVIDIA support. Try again.';
      });
  }

  async function review(show: boolean) {
    reviewing = show;
    await tick();
    (show ? cancelButton : setupButton)?.focus();
  }

  async function acceptAndInstall() {
    if (modelSetup || busy || !reviewing) return;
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
    setupButton?.focus();
    cancelling = true;
    try {
      await invoke('cancel_nvidia');
    } catch {
      cancelling = false;
      error = 'Could not cancel setup. Try again.';
    }
  }
</script>

<section aria-label="Optional acceleration" class="grid gap-2">
  <h3 class="font-semibold">Optional NVIDIA acceleration</h3>
  <div role="status" class="grid gap-2 border-t border-line pt-3">
    {#if offlineSetup.running}Offline setup in progress. {inModels ? 'Select View setup progress to manage downloads.' : 'Open Models to manage downloads.'}
    {:else if offlineSetup.single}Model download in progress. {inModels ? 'NVIDIA setup will be available when it finishes.' : 'Open Models to view progress or cancel.'}
    {:else if action === 'Checking'}Checking NVIDIA support…
    {:else if action === 'Unknown'}NVIDIA status unknown.
    {:else if action === 'Unavailable'}Optional CUDA setup requires a supported NVIDIA GPU and driver on Windows x64.
    {:else if action === 'Installed'}Verified. Restart Weedout with Automatic selected to try CUDA.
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
</section>
