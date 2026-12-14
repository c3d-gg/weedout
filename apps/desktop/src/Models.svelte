<script module lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import type references from './references.json';

  export function openModels() {
    const trigger = document.querySelector<HTMLButtonElement>('button[aria-keyshortcuts="Control+M"]');
    trigger?.focus();
    trigger?.click();
  }

  export type Entry = {
    id: string; label: string; purpose: string; refinement: boolean;
    info?: Info; notice: string; references: (keyof typeof references)[];
  };
  type Info = [source: string, bytes: number, status: 'missing' | 'invalid' | 'verified' | 'unreadable', external: boolean, digest: string];
  // A rescan creates fresh catalog entries. Share each expensive hash check with the panel.
  const checks = new WeakMap<Entry, Promise<Info | undefined>>();
  export function checkModel(entry: Entry) {
    let check = checks.get(entry);
    if (!check) {
      check = invoke<Info>('model_status', { model: entry.id })
        .then(info => { entry.info = info; return entry.info; })
        .catch(() => undefined);
      checks.set(entry, check);
    }
    return check;
  }

  export type LoadCatalog = () => Promise<Entry[]>;
</script>

<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { Channel } from '@tauri-apps/api/core';
  import type { Snippet } from 'svelte';
  import { Button } from '@weedout/ui';
  import Acceleration, { accelerationBusy, offlineSetup } from './Acceleration.svelte';
  import Reference from './Reference.svelte';
  import BatchSetup from './BatchSetup.svelte';
  let batch = $state(false);

  const labels = {
    missing: 'Not installed', invalid: 'Invalid size or SHA-256',
    verified: 'Verified · SHA-256', unreadable: 'Cannot read model. Check permissions.',
  };
  type Advice = [id: string, threads: number, memory: number | null, eligible: boolean];
  let { model = $bindable(), device, loadCatalog, recovery, children }: { children: Snippet<[Snippet]>; recovery?: string; loadCatalog: LoadCatalog; model: string; device: string } = $props();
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
  let running = $state(false);
  let received = $state(0);
  let error = $state('');
  let failure = $state<{ id: string; message: string }>();
  const label = (id: string) => entries.find(item => item.id === id)?.label ?? id;
  const verified = (id: string) => info[id]?.[2] === 'verified';
  const groups = ['Installed', 'Available', 'Optional refinement'];
  const group = (item: Entry) => item.refinement ? 2 : verified(item.id) ? 0 : 1;

  async function scan(opening = false) {
    const request = ++probe;
    advice = undefined;
    void invoke<Advice>('model_recommendation', { cpu: device === 'cpu' })
      .then(value => { if (probe === request) advice = value; })
      .catch(() => { if (probe === request) advice = null; });
    if (running || scanning) return;
    scanning = true;
    error = '';
    info = {};
    try {
      entries = await loadCatalog();
      if (opening && recovery && entries.some(item => item.id === recovery)) selected = recovery;
      if (!entries.some(item => item.id === selected)) selected = model;
      if (!entries.some(item => item.id === selected)) selected = entries[0]?.id ?? '';
      await Promise.all(entries.map(async item => {
        info[item.id] = await checkModel(item);
      }));
    } catch {
      entries = [];
      error = 'Could not load the catalog.';
    } finally {
      scanning = false;
    }
  }

  function recheck() {
    selector?.focus();
    failure = undefined;
    acceleration?.rescan();
    void scan();
  }

  async function download() {
    if (offlineSetup.running || running || scanning) return;
    const id = selected;
    const details = info[id];
    if (!details || details[3] || verified(id)) return;
    failure = undefined;
    error = '';
    received = 0;
    running = true;
    const progress = new Channel<number>();
    progress.onmessage = bytes => received = bytes;
    await tick();
    cancel?.focus();
    try {
      await invoke('download_model', { progress, model: id });
      details[2] = 'verified';
    } catch (reason) {
      failure = { id, message: typeof reason === 'string' ? reason : 'Download interrupted.' };
    } finally {
      const restore = cancel === document.activeElement;
      running = false;
      await tick();
      if (restore) (action ?? selector)?.focus();
    }
  }
</script>

<!-- Keep transfer state alive when Settings closes or switches tabs. -->
{@render children(content)}
{#snippet content()}
  {#if batch}
    <BatchSetup bind:model {device} {loadCatalog} oncontinue={() => batch = false} />
  {:else}
  <section {@attach () => { void untrack(() => scan(true)); }} class="mt-4 grid grid-cols-1 gap-3 text-sm">
    <Button disabled={running || scanning || accelerationBusy()} onclick={() => batch = true}>Set up offline use</Button>
    <h3 class="font-semibold">Background removal</h3>
    {#if advice}
      <p>Recommended · {label(advice[0])}</p>
      <p class="text-xs text-muted">{advice[1] || 'Unknown'} threads · {advice[2] === null ? 'Memory unknown' : advice[2] + ' GiB RAM'} ·
        {device === 'cpu' ? 'CPU only' : advice[3] ? 'NVIDIA eligible · CUDA unconfirmed' : 'No eligible GPU detected'}.
        General needs 16 GiB and either 8 threads or an eligible GPU in Automatic for this recommendation. Otherwise we suggest Lite.</p>
    {:else if advice === null}
      <p role="status">Hardware check failed. Rescan to retry the recommendation.</p>
    {/if}
    <p>New photos · {label(model)}</p>
    <select bind:this={selector} aria-label="Model" class="w-full rounded border border-line bg-panel p-2"
      disabled={running} bind:value={selected} onchange={() => error = ''}>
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
    {#if info[selected]}
      {@const [source, size, status, external, digest] = info[selected]!}
      <p role="status">{labels[status]}</p>
      <p>{(size / 1e6).toFixed(1)} MB · {size.toLocaleString('en-US')} bytes</p>
      <p class="break-all text-xs text-muted">{source}</p>
      <p class="break-all text-xs text-muted">SHA-256 · {digest}</p>
      {#if entry}
        <p>{entry.notice}</p>
        <div class="flex flex-wrap gap-2">
          {#each entry.references as name}<Reference {name} />{/each}
        </div>
      {/if}
      <p>ONNX weight rights remain under review. Check permission for your intended use, including commercial use, before downloading.</p>

      {#if running}
        <progress aria-label="Model download" class="w-full" value={received} max={size}></progress>
        <p role="status">{received === size ? 'Verifying SHA-256…' : 'Downloading · ' + Math.floor(100 * received / size) + '%'}</p>
        <Button bind:ref={cancel} aria-disabled={received === size} onclick={() => received !== size && invoke('cancel_model').catch(() => error = 'Could not cancel. Try again.')}>Cancel</Button>
      {:else if external}
        <p>Using WEEDOUT_WEIGHTS. Clear it and restart to download here.</p>
      {:else if !verified(selected)}
        <Button bind:ref={action} disabled={scanning} onclick={download}>{failure?.id === selected ? 'Retry' : status === 'missing' ? 'Download' : 'Repair'}</Button>
      {/if}
    {:else if scanning}
      <p role="status">Checking local models…</p>
    {:else}
      <p role="alert">{error || 'Could not check the model.'}</p>
      <Button onclick={recheck}>Retry</Button>
    {/if}
    {#if failure?.id === selected && info[selected] && !verified(selected)}
      <p role="alert" class="text-error">{failure.message}</p>
    {/if}
    {#if error && info[selected]}<p role="alert" class="text-error">{error}</p>{/if}
    <Button variant="ghost" disabled={running || scanning} onclick={recheck}>Rescan</Button>
    <Acceleration bind:this={acceleration} />
  </section>
  {/if}
{/snippet}
