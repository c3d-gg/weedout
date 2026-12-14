<script module lang="ts">
  import type { Entry, LoadCatalog } from './Models.svelte';
  import { names, descriptions, matteAvailability } from './modelCopy';
  import Recommendation, { type Advice } from './Recommendation.svelte';

  type Item = {
    id: string; entry?: Entry; source: string; size: number; status: string;
    verified?: boolean; blocked?: boolean; selected?: boolean; unfinished?: boolean; installedHere?: boolean;
  };
  // Keep transfers observable across dialog dismissal and reopening.
  let items = $state<Item[]>([]);
  let advice = $state<Advice | null>();
  let current = $state('');
  let cancelling = $state(false);
  let cancelError = $state('');
  let received = $state(0);
  const size = (bytes: number) => bytes >= 1e9 ? (bytes / 1e9).toFixed(2) + ' GB' : Math.ceil(bytes / 1e6) + ' MB';
</script>

<script lang="ts">
  import { checkModel } from './modelStatus';
  import { onMount, tick, untrack } from 'svelte';
  import { Channel, invoke } from '@tauri-apps/api/core';
  import { Button } from '@weedout/ui';
  import { accelerationBusy, offlineSetup } from './Acceleration.svelte';
  import Reference from './Reference.svelte';

  let { model = $bindable(), device, loadCatalog, oncontinue, tour = false }: {
    tour?: boolean;
    model: string; device: string; loadCatalog: LoadCatalog; oncontinue: () => void;
  } = $props();
  let scanning = $state(!current);
  let mounted = false;
  let continueButton = $state<HTMLButtonElement>();
  let active = $derived(items.find(item => item.entry && !item.entry.refinement && item.id === model && item.verified));
  let selected = $derived(items.filter(item => item.selected && !item.verified && !item.blocked));
  const nvidiaPending = $derived(selected.some(item => item.id === 'nvidia'));
  const retry = $derived(selected.some(item => item.unfinished));
  const submitLabel = $derived(nvidiaPending ? 'Accept both and download' : retry ? 'Retry unfinished' : 'Download selected');
  let cancelButton = $state<HTMLButtonElement>();
  let total = $derived(selected.reduce((sum, item) => sum + item.size, 0));
  let storage = $derived(items.reduce((sum, item) => sum + (item.entry && item.verified ? item.size : 0), 0));

  async function inspect(id: string, entry?: Entry): Promise<Item> {
    try {
      if (id === 'nvidia') {
        const [action, size] = await invoke<[string, number]>('nvidia_status');
        const verified = action === 'Verify';
        return { id, size, source: 'NVIDIA and ONNX Runtime · PyPI', verified,
          blocked: action === 'Unavailable', status: verified ? 'Verified' : action === 'Unavailable'
            ? 'Requires a supported NVIDIA GPU and driver on Windows x64.' : action };
      }
      if (entry) {
        const info = await checkModel(entry);
        if (!info) throw new Error('Model check failed');
        const [source, size, state, external] = info;
        const verified = state === 'verified';
        return { id, entry, size, source, verified, blocked: external || id === 'matte',
          status: verified ? 'Verified' : external ? 'Clear WEEDOUT_WEIGHTS and restart to download.'
            : state === 'missing' ? 'Not installed' : 'Needs repair · ' + state };
      }
    } catch { /* Keep other choices available. */ }
    return { id, entry, source: '', size: 0, blocked: true, status: 'Check failed. Rescan to retry.' };
  }

  function chooseInstalled(original: string, selections: Item[]) {
    if (original !== model) return;
    const installed = (item: Item) => item.verified && item.entry && !item.entry.refinement;
    const next = items.find(item => item.id === advice?.[0] && installed(item))
      ?? selections.find(installed);
    if (next && next.id !== original) model = next.id;
  }

  let scanId = 0;
  async function scan(rescan = false) {
    if (accelerationBusy()) return;
    const request = ++scanId;
    const original = model;
    scanning = true;
    const [catalog, recommendation] = await Promise.all([
      loadCatalog().catch(() => []),
      invoke<Advice>('model_recommendation', { cpu: device === 'cpu' }).catch(() => null),
    ]);
    const checked = await Promise.all(Object.keys(names).map(id => inspect(id, catalog.find(entry => entry.id === id))));
    if (!mounted || current || request !== scanId) return;
    if (rescan) {
      for (const item of checked) {
        const previous = items.find(other => other.id === item.id);
        if (!item.verified && !item.blocked && previous?.selected) {
          item.selected = true;
          item.unfinished = previous.unfinished;
        }
      }
    }
    items = checked;
    advice = recommendation;
    // Browsing the tour must not replace a saved preference.
    if (!tour && !active) chooseInstalled(original, []);
    cancelError = '';
    scanning = false;
  }
  onMount(() => {
    mounted = true;
    if (!current) void scan();
    return () => { mounted = false; };
  });

  // A single download can finish while the tour is open.
  let waiting = false;
  $effect(() => {
    if (offlineSetup.single || accelerationBusy()) waiting = true;
    else if (waiting) {
      waiting = false;
      untrack(() => void scan(true));
    }
  });

  async function cancel() {
    if (!current || cancelling) return;
    cancelling = true;
    try {
      await invoke(current === 'nvidia' ? 'cancel_nvidia' : 'cancel_model');
    } catch {
      cancelError = 'Could not stop the current transfer. Remaining downloads cancelled.';
    }
  }

  async function download() {
    if (offlineSetup.running || offlineSetup.single || accelerationBusy() || scanning || !selected.length) return;
    offlineSetup.running = true;
    cancelError = '';
    const queue = selected;
    const original = model;
    const preserve = !!active;
    void tick().then(() => cancelButton?.focus());
    for (const item of queue) item.status = 'Queued';
    for (const item of queue) {
      if (cancelling) {
        item.status = 'Cancelled before download';
        item.unfinished = true;
        continue;
      }
      current = item.id;
      received = 0;
      const progress = new Channel<number>();
      let cancelRetried = false;
      progress.onmessage = bytes => {
        if (current !== item.id) return;
        received = bytes;
        // Cancel can reach the host before the transfer registers its handler.
        if (cancelling && !cancelRetried) {
          cancelRetried = true;
          void invoke(item.id === 'nvidia' ? 'cancel_nvidia' : 'cancel_model').catch(() => {});
        }
      };
      try {
        if (item.id === 'nvidia') await invoke('install_nvidia', { progress, acceptedTerms: true });
        else await invoke('download_model', { progress, model: item.id });
        if (item.entry?.info) item.entry.info[2] = 'verified';
        item.verified = true;
        item.installedHere = true;
        item.selected = false;
        item.status = 'Verified';
      } catch (error) {
        item.unfinished = true;
        item.status = typeof error === 'string' ? error : 'Download interrupted.';
      }
    }
    current = '';
    offlineSetup.running = false;
    cancelling = false;
    if (!preserve) chooseInstalled(original, queue);
    if (!mounted) return;
    await tick();
    continueButton?.focus();
  }
</script>

<section aria-label="Offline setup" class="mt-4 grid min-w-0 gap-3 text-sm">
  {#if accelerationBusy()}
    <p role="status">NVIDIA setup is running in Settings. Choices will refresh when it finishes.</p>
  {:else if scanning}
    <p role="status">Checking this PC…</p>
  {:else}
    <Recommendation {advice} {device} label={advice ? names[advice[0]] : ''} />
    {#each [false, true] as extras}
      <fieldset class="grid min-w-0 gap-2">
        <legend class="mb-1 font-semibold">{extras ? 'Optional extras' : 'Background removal'}</legend>
        {#each items.filter(item => (item.id === 'nvidia' || item.id === 'matte') === extras) as item (item.id)}
          <div class="grid min-w-0 gap-1 rounded-lg border border-line p-3">
            <label class="flex items-center gap-2 font-medium">
              <input class="accent-accent" type="checkbox" disabled={!!current || item.blocked || item.verified} bind:checked={item.selected} />
              {names[item.id]}
            </label>
            <p class="text-xs">{descriptions[item.id]}</p>
            {#if item.id === 'matte'}<p>{matteAvailability}</p>{/if}
            {#if current === item.id}
              <progress class="w-full" aria-label={names[item.id]} value={received} max={item.size}></progress>
              <p role="status">{received >= item.size ? 'Verifying…' : 'Downloading · ' + Math.floor(100 * received / item.size) + '%'}</p>
            {:else}
              <p class:text-error={item.unfinished && !item.verified}><span>{item.status}</span>{item.size ? ' · ' + size(item.size) : ''}</p>
            {/if}
            <p class="break-all text-xs text-muted">{item.source}</p>
            {#if item.entry}
              {#if item.entry.info}
                <p class="break-all text-xs text-muted">{item.size.toLocaleString('en-US')} bytes · SHA-256 · {item.entry.info[4]}</p>
              {/if}
              <div class="text-xs">
                <p>{item.entry.notice}</p>
                <div class="flex flex-wrap gap-2">
                  {#each item.entry.references as name}<Reference {name} />{/each}
                </div>
              </div>
            {/if}
          </div>
        {/each}
      </fieldset>
    {/each}
    {#if !items.some(item => item.entry && !item.entry.refinement && (item.selected || item.verified))}
      <p>Extras alone cannot remove backgrounds. Fine detail refines a cutout and NVIDIA accelerates processing. Choose a removal model to start.</p>
    {/if}
    <p aria-live="polite">Download total · up to {size(total)}</p>
    <p>Installed model storage · {size(storage)}</p>
    <p aria-live="polite">Active model · {active ? names[active.id] : 'None verified'}</p>
    {#if nvidiaPending}
      {#if retry}<p>Retry unfinished downloads by accepting both agreements again.</p>{/if}
      <p>Allow 5 GB free. Review the CUDA 12.9 and cuDNN 9.29 agreements and supplements.
        By choosing {submitLabel} with NVIDIA acceleration checked, you accept both agreements.</p>
      <div class="flex flex-wrap gap-2"><Reference name="CUDA agreement" /><Reference name="cuDNN agreement" /></div>
    {/if}
    {#if cancelError}<p role="alert">{cancelError}</p>{/if}
    {#if offlineSetup.single}<p role="status">Model download in progress in Settings.</p>{/if}
    {#if selected.length || current}
      <Button disabled={!!current || offlineSetup.single || accelerationBusy()} onclick={download}>{submitLabel}</Button>
    {/if}
    {#if current}
      <Button bind:ref={cancelButton} disabled={cancelling} onclick={cancel}>{cancelling ? 'Cancelling…' : 'Cancel downloads'}</Button>
    {/if}
    <Button bind:ref={continueButton} disabled={!!current} onclick={() => {
      if (!tour && !active) chooseInstalled(model, items.filter(item => item.installedHere));
      oncontinue();
    }}>Continue</Button>
    <Button variant="ghost" disabled={!!current} onclick={() => scan(true)}>Rescan</Button>
  {/if}
</section>
