<script lang="ts">
  import { untrack } from 'svelte';
  import { replacePreview } from './preview';
  import { modes } from './Edges.svelte';
  import type { Entry } from './Models.svelte';
  import type { Cutout } from './stroke';
  import { Button } from '@weedout/ui';
  import { Channel, invoke } from '@tauri-apps/api/core';

  let { catalog, recovery = $bindable(), model = $bindable(), metadata, cpu = $bindable(), photoId, result = $bindable(), running = $bindable(false), disabled = false }:
    { catalog: Entry[]; recovery?: string; model: string; metadata?: Cutout; cpu: string; photoId: number; result?: string; running?: boolean; disabled?: boolean } = $props();
  // The manager sets a default for new photos. This editor owns its next request.
  const initial = untrack(() => catalog.length ? model : 'lite');
  let requested = $state<string>();
  const next = $derived(requested ?? metadata?.segmenter ?? initial);
  const segmenters = $derived(catalog.filter(item => !item.refinement));
  const label = (id: string) => segmenters.find(item => item.id === id)?.label ?? id;
  let stages = $state<string[]>([]);
  let error = $state('');
  let committing = $state(false);
  let guard: HTMLDialogElement;
  let proposed = $state('');
  let fresh = $state<string>();
  const visible = $derived(metadata?.url === result ? metadata : undefined);
  // A failed preview or metadata read can hide edits. Only a fresh segmentation is known clean.
  const protect = $derived(visible?.corrected ?? (!!result && result !== fresh));
  let request = 0;
  let disposed = false;
  $effect(() => () => { disposed = true; });

  function choose(value: string) {
    if (disabled || committing || guard.open) return;
    if (protect) {
      proposed = value;
      guard.showModal();
    } else void process(value, false);
  }

  async function process(value: string, confirmed: boolean) {
    if (disabled || committing) return;
    if (value !== next) model = value;
    requested = value;
    const id = ++request;
    const current = () => !disposed && id === request;
    recovery = undefined;
    running = true;
    error = '';
    stages = [];
    const progress = new Channel<string>();
    progress.onmessage = stage => { if (current() && running) stages.push(stage); };
    try {
      const ready = await invoke<boolean>('process_photo', { photoId, request: id, confirmed, model: value, cpu: cpu === 'cpu', progress });
      if (!current()) return;
      if (!ready) {
        stages = [];
        return;
      }
      committing = true;
      const png = await invoke<ArrayBuffer>('accept_processing', { photoId, request: id });
      if (current() && png.byteLength) fresh = result = replacePreview(result, png);
    } catch (reason) {
      if (current()) {
        recovery = value;
        error = typeof reason === 'string' ? reason : 'Processing failed. Retry the cutout.';
      }
    } finally {
      if (current()) {
        running = false;
        committing = false;
      }
    }
  }
</script>

<dialog bind:this={guard} aria-label="Replace cutout?" class="m-auto w-[min(24rem,100%-2rem)] rounded-xl bg-panel p-5 text-ink backdrop:bg-black/50">
  <p>Reprocess with {label(proposed)}? This replaces the current corrections. Undo restores them.</p>
  <div class="mt-4 flex justify-end gap-4">
    <Button onclick={() => guard.close()}>Cancel</Button>
    <Button onclick={() => { guard.close(); void process(proposed, true); }}>Reprocess</Button>
  </div>
</dialog>

<section class="grid justify-items-center gap-2 text-sm" aria-label="Background removal">
  <div class="flex flex-wrap items-center justify-center gap-3">
    <select aria-label="Processing device" class="rounded border border-line bg-panel p-2" disabled={running} bind:value={cpu}>
      <option value="auto">Automatic</option>
      <option value="cpu">CPU only</option>
    </select>
    <label>Next model
      <select class="rounded border border-line bg-panel p-2" value={next} disabled={disabled || committing || (running && protect)}
        onchange={event => {
          const value = event.currentTarget.value;
          event.currentTarget.value = next;
          choose(value);
        }}>
        {#each segmenters as item (item.id)}
          <option value={item.id}>{item.label}</option>
        {:else}
          <option value={next}>{next} (catalog unavailable)</option>
        {/each}
      </select>
    </label>
    <Button aria-disabled={running || disabled} aria-busy={running} onclick={() => !running && choose(next)}>
      {running ? 'Processing…' : error ? 'Retry' : result ? 'Run again' : 'Remove background'}
    </Button>
  </div>
  <div role="status" class="text-center text-xs text-muted">
    {#if visible}
      <p>Showing · {visible.model ?? 'Model unknown'}{visible.device ? ' · ' + visible.device : ''}</p>
      <p>{visible.width} × {visible.height} px · {visible.run ?? 'Saved cutout · ' + modes.find(([id]) => id === visible.edge)?.[1]}</p>
    {/if}
    {#if running || error || !visible}
      {#each stages as stage}<p>{stage}</p>{/each}
    {/if}
    {#if running}{#if !stages.length}Waiting for processor…{/if} <progress aria-label="Processing"></progress>
    {:else if result && !error}<span class="complete">Cutout ready</span>{/if}
  </div>
  {#if error}<p class="text-center text-error" role="alert">{error}</p>{/if}
</section>
