<script module lang="ts">
  import { invoke } from '@tauri-apps/api/core';

  export type NvidiaStatus = 'Unavailable' | 'Verified';
  export const nvidiaStatus = () => invoke<NvidiaStatus>('nvidia_status');
  export const offlineSetup = $state({ running: false, single: false });
  export const unavailable = 'Automatic NVIDIA installation and repair are unavailable while license terms are under review. You can use CPU only.';
</script>

<script lang="ts">
  import { untrack } from 'svelte';

  let { inModels = false }: { inModels?: boolean } = $props();
  let status = $state<NvidiaStatus | 'Checking' | 'Unknown'>('Checking');
  let request = 0;
  $effect(() => {
    if (!offlineSetup.running && !offlineSetup.single) untrack(rescan);
  });

  export function rescan() {
    const id = ++request;
    status = 'Checking';
    nvidiaStatus()
      .then((result) => { if (id === request) status = result; })
      .catch(() => { if (id === request) status = 'Unknown'; });
  }
</script>

<section aria-label="Optional acceleration" class="grid gap-2">
  <h3 class="font-semibold">Optional NVIDIA acceleration</h3>
  <div role="status" class="grid gap-2 border-t border-line pt-3">
    {#if offlineSetup.running}Offline setup in progress. {inModels ? 'Select View setup progress to manage downloads.' : 'Open Models to manage downloads.'}
    {:else if offlineSetup.single}Model download in progress. {inModels ? '' : 'Open Models to view progress or cancel.'}
    {:else if status === 'Checking'}Checking NVIDIA support…
    {:else if status === 'Verified'}NVIDIA libraries verified. Use Automatic to try CUDA.
    {:else}
      {#if status === 'Unknown'}NVIDIA status unknown.{/if}
      {unavailable}
    {/if}
  </div>
</section>
