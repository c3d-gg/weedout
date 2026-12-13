<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { Channel, invoke } from '@tauri-apps/api/core';
  import { Button, Dialog } from '@weedout/ui';
  import Acceleration from './Acceleration.svelte';
  import Reference from './Reference.svelte';

  type Entry = { id: string; label: string; purpose: string; refinement: boolean };
  type Info = [source: string, bytes: number, status: string, external: boolean, digest: string];
  type Advice = [id: string, threads: number, memory: number | null, eligible: boolean];
  let { model = $bindable(), device }: { model: string; device: string } = $props();
  let selector = $state<HTMLSelectElement>();
  let action = $state<HTMLButtonElement>();
  let entries = $state<Entry[]>([]);
  let selected = $state('');
  let entry = $derived(entries.find(item => item.id === selected));
  let info = $state<Record<string, Info | undefined>>({});
  let advice = $state<Advice>();
  let probe = 0;
  let rescan = $state(0);
  let scanning = $state(false);
  let running = $state(false);
  let received = $state(0);
  let error = $state('');
  let failed = $state('');
  const label = (id: string) => entries.find(item => item.id === id)?.label ?? id;
  const verified = (id: string) => info[id]?.[2].startsWith('Verified');
  const groups = ['Installed', 'Available', 'Optional refinement'];
  const group = (item: Entry) => item.refinement ? 2 : verified(item.id) ? 0 : 1;

  async function scan() {
    const request = ++probe;
    advice = undefined;
    void invoke<Advice>('model_recommendation', { cpu: device === 'cpu' })
      .then(value => { if (probe === request) advice = value; })
      .catch(() => { if (probe === request) advice = ['lite', 0, null, false]; });
    if (running || scanning) return;
    scanning = true;
    error = '';
    info = {};
    try {
      entries = await invoke<Entry[]>('model_catalog');
      if (!entries.some(item => item.id === selected)) selected = model;
      if (!entries.some(item => item.id === selected)) selected = entries[0]?.id ?? '';
      await Promise.all(entries.map(async ({ id }) => {
        info[id] = await invoke<Info>('model_status', { model: id }).catch(() => undefined);
      }));
    } catch {
      error = 'Could not load the catalog.';
    } finally {
      scanning = false;
    }
  }

  async function download() {
    if (running || scanning) return;
    const id = selected;
    const details = info[id];
    if (!details || details[3] || verified(id)) return;
    failed = error = '';
    received = 0;
    running = true;
    const progress = new Channel<number>();
    progress.onmessage = bytes => received = bytes;
    await tick();
    const initial = document.activeElement;
    try {
      await invoke('download_model', { progress, model: id });
      details[2] = 'Verified · SHA-256';
    } catch (reason) {
      failed = id;
      error = typeof reason === 'string' ? reason : 'Download interrupted.';
    } finally {
      const restore = initial === document.activeElement;
      running = false;
      await tick();
      if (restore) (action ?? selector)?.focus();
    }
  }
</script>

<Dialog title="Models" shortcut="Control+M">
  {#snippet trigger()}Models{/snippet}
  <section {@attach () => { void untrack(scan); }} class="mt-4 grid grid-cols-1 gap-3 text-sm">
    <h3 class="font-semibold">Background removal</h3>
    {#if advice}
      <p>Recommended · {label(advice[0])}</p>
      <p class="text-xs text-muted">{advice[1] || 'Unknown'} threads · {advice[2] === null ? 'Memory unknown' : advice[2] + ' GiB RAM'} ·
        {device === 'cpu' ? 'CPU only' : advice[3] ? 'NVIDIA eligible · CUDA unconfirmed' : 'No eligible GPU detected'}.
        General needs 16 GiB and either 8 threads or an eligible GPU in Automatic for this recommendation. Otherwise we suggest Lite.</p>
    {/if}
    <p>New photos · {label(model)}</p>
    <select bind:this={selector} aria-label="Model" class="w-full rounded border border-line bg-panel p-2"
      disabled={running} bind:value={selected} onchange={() => error = ''}>
      {#each groups as name, index}
        <optgroup label={name}>
          {#each entries.filter(item => group(item) === index) as item (item.id)}
            <option value={item.id}>{item.label}</option>
          {/each}
        </optgroup>
      {/each}
    </select>
    {#if entry}
      <p>{entry.purpose}</p>
      {#if !entry.refinement && selected !== model}
        <Button variant="ghost" onclick={() => model = selected}>Use for new photos</Button>
      {/if}
    {/if}
    {#if info[selected]}
      {@const [source, size, status, external, digest] = info[selected]!}
      <p role="status">{status}</p>
      <p>{(size / 1e6).toFixed(1)} MB · {size.toLocaleString('en-US')} bytes</p>
      <p class="break-all text-xs text-muted">{source}</p>
      <p class="break-all text-xs text-muted">SHA-256 · {digest}</p>
      {#if entry?.refinement}
        <p>rembg’s <Reference name="ViTMatte export" /> uses a fixed 1024 × 1024 input.
          The <Reference name="checkpoint card" /> lists Apache-2.0.
          <Reference name="Distinctions-646" /> describes academic, noncommercial dataset access.</p>
      {:else}
        <p>See the <Reference name="rembg upload" /> and the author’s <Reference name="BiRefNet v1" />.
          Coverage of this export under the code’s MIT license is unconfirmed. Review <Reference name="DIS5K terms" />.</p>
      {/if}
      <p>ONNX weight rights remain under review. Check permission for your intended use, including commercial use, before downloading.</p>

      {#if running}
        <progress aria-label="Model download" class="w-full" value={received} max={size}></progress>
        <p role="status">{received === size ? 'Verifying SHA-256…' : 'Downloading · ' + Math.floor(100 * received / size) + '%'}</p>
        <Button disabled={received === size} onclick={() => invoke('cancel_model').catch(() => error = 'Could not cancel. Try again.')}>Cancel</Button>
      {:else if external}
        <p>Using WEEDOUT_WEIGHTS. Clear it and restart to download here.</p>
      {:else if !verified(selected)}
        <Button bind:ref={action} disabled={scanning} onclick={download}>{failed === selected ? 'Retry' : status === 'Not installed' ? 'Download' : 'Repair'}</Button>
      {/if}
    {:else if scanning}
      <p role="status">Checking local models…</p>
    {:else}
      <p role="alert">{error || 'Could not check the model.'}</p>
      <Button onclick={scan}>Retry</Button>
    {/if}
    {#if error && info[selected]}<p role="alert" class="text-error">{error}</p>{/if}
    <Button variant="ghost" disabled={running || scanning} onclick={() => { rescan++; void scan(); }}>Rescan</Button>
    {#key rescan}<Acceleration />{/key}
  </section>
</Dialog>
