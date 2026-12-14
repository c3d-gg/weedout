<script module lang="ts">
  import { checkModel, type Entry, type Info } from './modelStatus';

  export function openModels() {
    const trigger = document.querySelector<HTMLButtonElement>('button[aria-keyshortcuts="Control+M"]');
    trigger?.focus();
    trigger?.click();
  }

  export type { Entry } from './modelStatus';
  export type LoadCatalog = () => Promise<Entry[]>;
</script>

<script lang="ts">
  import Recommendation, { type Advice } from './Recommendation.svelte';
  import { tick, untrack } from 'svelte';
  import { Channel, invoke } from '@tauri-apps/api/core';
  import type { Snippet } from 'svelte';
  import { Button } from '@weedout/ui';
  import Acceleration, { accelerationBusy, offlineSetup } from './Acceleration.svelte';
  import Reference from './Reference.svelte';
  import { matteAvailability } from './modelCopy';
  import BatchSetup from './BatchSetup.svelte';
  let batch = $state(false);
  let batchVisible = $state(false);
  $effect(() => {
    if (!offlineSetup.running && !batchVisible) batch = false;
  });

  const labels = {
    missing: 'Not installed', invalid: 'Invalid size or SHA-256',
    verified: 'Verified · SHA-256', unreadable: 'Cannot read model. Check permissions.',
  };
  let { model = $bindable(), device, loadCatalog, recovery, children, onremoved }: {
    children: Snippet<[Snippet]>; recovery?: string; loadCatalog: LoadCatalog;
    model: string; device: string; onremoved: (id: string) => void;
  } = $props();
  let selector = $state<HTMLSelectElement>();
  let cancel = $state<HTMLButtonElement>();
  let action = $state<HTMLButtonElement>();
  let entries = $state<Entry[]>([]);
  let selected = $state('');
  let entry = $derived(entries.find(item => item.id === selected));
  let info = $state<Record<string, Info | undefined>>({});
  let advice = $state<Advice | null>();
  let probe = 0;
  let acceleration = $state<ReturnType<typeof Acceleration>>();
  let scanning = $state(false);
  const running = $derived(offlineSetup.single);
  const backgroundSetup = $derived(offlineSetup.running || accelerationBusy());
  let received = $state(0);
  let error = $state('');
  let storage = $state<Record<string, number | null>>();
  let confirming = $state('');
  let removing = $state(false);
  const checksDisabled = $derived(running || scanning || removing || backgroundSetup);
  let notice = $state('');
  const size = (bytes: number) => bytes >= 1e9 ? (bytes / 1e9).toFixed(2) + ' GB'
    : bytes >= 1e6 ? +(bytes / 1e6).toFixed(1) + ' MB' : bytes.toLocaleString('en-US') + ' bytes';
  async function refreshStorage() {
    storage = await invoke<[string, number | null][]>('component_storage').then(Object.fromEntries).catch(() => undefined);
  }
  async function remove(id: string) {
    if (removing || running || offlineSetup.running || accelerationBusy() || !storage || confirming !== id) return;
    removing = true;
    confirming = notice = error = '';
    try {
      await invoke('remove_component', { component: id, expected: storage[id] });
      onremoved(id);
      failure = undefined;
      await scan(false, model === id);
      acceleration?.rescan();
      if (id === 'nvidia') notice = 'NVIDIA acceleration removed. Automatic will fall back to CPU.';
      else if (id === 'matte') notice = 'Fine detail removed. Standard replaces it for new photos.';
      else {
        const remaining = entries.filter(item => !item.refinement && verified(item.id));
        const next = remaining.find(item => item.id === advice?.[0]) ?? remaining[0];
        if (next && model === id) {
          model = next.id;
          notice = label(id) + ' removed. New photos now use ' + next.label + '.';
        } else notice = label(id) + ' removed.';
      }
    } catch (reason) {
      await scan();
      error = typeof reason === 'string' ? reason : 'Removal failed. Verify the files and try again.';
    } finally {
      removing = false;
      await tick();
      selector?.focus();
    }
  }
  let failure = $state<{ id: string; message: string }>();
  const label = (id: string) => entries.find(item => item.id === id)?.label ?? id;
  const verified = (id: string) => info[id]?.[2] === 'verified';
  const groups = ['Installed', 'Available', 'Optional refinement'];
  const group = (item: Entry) => item.refinement ? 2 : verified(item.id) ? 0 : 1;

  async function scan(opening = false, needFallback = false) {
    if (backgroundSetup || running || scanning) return;
    const request = ++probe;
    advice = undefined;
    const recommendation = invoke<Advice>('model_recommendation', { cpu: device === 'cpu' })
      .then(value => { if (probe === request) advice = value; })
      .catch(() => { if (probe === request) advice = null; });
    scanning = true;
    confirming = '';
    if (opening) notice = '';
    error = '';
    info = {};
    try {
      entries = await loadCatalog();
      if (opening && recovery && entries.some(item => item.id === recovery)) selected = recovery;
      if (!entries.some(item => item.id === selected)) selected = model;
      if (!entries.some(item => item.id === selected)) selected = entries[0]?.id ?? '';
      await Promise.all([refreshStorage(), ...entries.map(async item => {
        info[item.id] = await checkModel(item);
      })]);
      if (needFallback) await recommendation;
    } catch {
      entries = [];
      error = 'Could not load the catalog.';
    } finally {
      scanning = false;
    }
  }

  function recheck() {
    if (checksDisabled) return;
    selector?.focus();
    failure = undefined;
    acceleration?.rescan();
    void scan();
  }

  async function download() {
    if (checksDisabled) return;
    const id = selected;
    const details = info[id];
    if (!details || details[3] || verified(id)) return;
    failure = undefined;
    confirming = '';
    error = '';
    received = 0;
    offlineSetup.single = true;
    const progress = new Channel<number>();
    progress.onmessage = bytes => received = bytes;
    await tick();
    cancel?.focus();
    try {
      await invoke('download_model', { progress, model: id });
      details[2] = 'verified';
      notice = '';
      await refreshStorage();
    } catch (reason) {
      failure = { id, message: typeof reason === 'string' ? reason : 'Download interrupted.' };
    } finally {
      const restore = cancel === document.activeElement;
      offlineSetup.single = false;
      await tick();
      if (restore) (action ?? selector)?.focus();
    }
  }
</script>

<!-- Keep transfer state alive when Settings closes or switches tabs. -->
{@render children(content)}
{#snippet content()}
  {#if batch}
    <div {@attach () => { batchVisible = true; return () => { batchVisible = false; }; }}>
      <BatchSetup bind:model {device} {loadCatalog} oncontinue={() => batch = false} />
    </div>
  {:else}
  <section {@attach () => {
    if (!backgroundSetup) untrack(() => void scan(true));
  }} class="mt-4 grid grid-cols-1 gap-3 text-sm">
    <Recommendation {advice} {device} label={advice ? label(advice[0]) : ''} />
    <div class="flex flex-wrap items-center justify-between gap-2">
      <p>{backgroundSetup ? 'Storage will refresh after setup.' : storage ? 'Installed · ' + size(Object.values(storage).reduce<number>((sum, bytes) => sum + (bytes ?? 0), 0)) : scanning ? 'Checking storage…' : 'Storage unavailable'}</p>
      <Button variant="ghost" disabled={checksDisabled} onclick={recheck}>Rescan</Button>
    </div>
    {#if storage && Object.values(storage).includes(null)}
      <p class="text-xs text-muted">External, shared or inaccessible files are excluded and cannot be removed here.</p>
    {/if}
    {#if notice}<p role="status">{notice}</p>{/if}
    {#if !scanning && entries.length && entries.every(item => item.refinement || (info[item.id] && !verified(item.id)))}
      <p>Install a removal model to process new photos. Saved edits still work offline.</p>
    {/if}
    <Button disabled={running || scanning || removing || accelerationBusy()} onclick={() => batch = true}>{offlineSetup.running ? 'View setup progress' : 'Set up offline use'}</Button>
    <h3 class="font-semibold">{entry?.refinement ? 'Fine detail / ViTMatte' : 'Background removal'}</h3>
    <p>New photos · {label(model)}</p>
    <select bind:this={selector} aria-label="Model" class="w-full rounded border border-line bg-panel p-2"
      disabled={running || removing} bind:value={selected} onchange={() => confirming = error = ''}>
      {#each groups as name, index}
        {@const members = entries.filter(item => group(item) === index)}
        {#if members.length}
          <optgroup label={name}>
            {#each members as item (item.id)}
              <option value={item.id}>{item.label}</option>
            {/each}
          </optgroup>
        {/if}
      {/each}
    </select>
    {#if entry}
      <p>{entry.purpose}</p>
      {#if !entry.refinement && selected !== model}
        <Button variant="ghost" onclick={() => { model = selected; selector?.focus(); }}>Use for new photos</Button>
      {/if}
    {/if}
    {#if backgroundSetup}
      <p role="status">Setup in progress. Storage and model status will refresh when it finishes.</p>
    {:else if info[selected]}
      {@const [source, size, status, external, digest] = info[selected]!}
      <p role="status">{labels[status]}</p>
      <p>{selected === 'matte' ? 'Local model' : 'Download'} · {(size / 1e6).toFixed(1)} MB · {size.toLocaleString('en-US')} bytes</p>
      <p class="break-all text-xs text-muted">{source}</p>
      <p class="break-all text-xs text-muted">SHA-256 · {digest}</p>
      {#if entry}
        <p>{entry.notice}</p>
        <div class="flex flex-wrap gap-2">
          {#each entry.references as name}<Reference {name} />{/each}
        </div>
      {/if}
      <p>ONNX weight rights remain under review. Check permission for your intended use, including commercial use.</p>

      {#if running}
        <progress aria-label="Model download" class="w-full" value={received} max={size}></progress>
        <p role="status">{received === size ? 'Verifying SHA-256…' : 'Downloading · ' + Math.floor(100 * received / size) + '%'}</p>
        <Button bind:ref={cancel} aria-disabled={received === size} onclick={() => received !== size && invoke('cancel_model').catch(() => error = 'Could not cancel. Try again.')}>Cancel</Button>
      {:else if selected === 'matte'}
        <p>{matteAvailability}</p>
      {:else if external}
        <p>Using WEEDOUT_WEIGHTS. Clear it and restart to download here.</p>
      {:else if !verified(selected)}
        <Button bind:ref={action} disabled={scanning || removing || offlineSetup.running} onclick={download}>{failure?.id === selected ? 'Retry' : status === 'missing' ? 'Download' : 'Repair'}</Button>
      {/if}
    {:else if scanning}
      <p role="status">Checking local models…</p>
    {:else}
      <p role="alert">{error || 'Could not check the model.'}</p>
      <Button disabled={checksDisabled} onclick={recheck}>Retry</Button>
    {/if}
    {#if failure?.id === selected && info[selected] && !verified(selected)}
      <p role="alert" class="text-error">{failure.message}</p>
    {/if}
    {#if error && info[selected]}<p role="alert" class="text-error">{error}</p>{/if}
    <Button variant="ghost" disabled={checksDisabled} onclick={recheck}>Verify</Button>
    {#if !info[selected]?.[3]}{@render removal(selected, label(selected))}{/if}
    <h3 class="font-semibold">Optional extras</h3>
    {#if entries.some(item => item.id === 'matte')}
      <Button variant="ghost" disabled={running || removing || scanning} onclick={() => {
        selected = 'matte';
        confirming = error = '';
        selector?.focus();
      }}>Manage Fine detail</Button>
    {/if}
    <Acceleration inModels bind:this={acceleration} />
    {@render removal('nvidia', 'NVIDIA acceleration')}
  </section>
  {/if}
{/snippet}

{#snippet removal(id: string, name: string)}
  {#if storage?.[id] && !scanning}
    <Button variant="ghost" disabled={running || removing || accelerationBusy() || offlineSetup.running}
      aria-expanded={confirming === id} onclick={() => confirming = confirming === id ? '' : id}>
      {confirming === id ? 'Keep files' : 'Remove ' + name}
    </Button>
    {#if confirming === id}
      <div role="group" aria-label="Confirm removal of {name}" class="grid gap-2 rounded-lg border border-line p-3">
        <p>Remove {name}? Free up to {size(storage[id])}. Saved edits stay editable and exportable.</p>
        <p>{id === 'nvidia' ? 'Automatic will use CPU.' : id === 'matte' ? 'Fine detail will stop working. Weedout cannot download a replacement.'
          : 'New cutouts will need another installed removal model or a download.'}</p>
        <Button disabled={running || accelerationBusy() || offlineSetup.running} onclick={() => remove(id)}>Confirm removal</Button>
      </div>
    {/if}
  {/if}
{/snippet}
