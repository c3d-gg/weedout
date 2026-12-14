<script lang="ts">
  import ProcessingPanel from './ProcessingPanel.svelte';
  import { untrack, type Snippet } from 'svelte';
  import { replacePreview } from './preview';
  import type { Entry } from './Models.svelte';
  import type { Cutout } from './stroke';
  import { Button } from '@weedout/ui';
  import { Channel, invoke } from '@tauri-apps/api/core';

  let { controls, manageModels, defaultEdge, refine, catalog, recovery = $bindable(), model = $bindable(), metadata, cpu = $bindable(), photoId, result = $bindable(), running = $bindable(false), disabled = false }:
    { controls?: Snippet; manageModels: () => void; defaultEdge: string; refine: (mode: string) => void; catalog: Entry[]; recovery?: string; model: string; metadata?: Cutout; cpu: string; photoId: number; result?: string; running?: boolean; disabled?: boolean } = $props();
  // The manager sets a default for new photos. This editor owns its next request.
  let pendingEdge = $state(untrack(() => defaultEdge));
  // Reconciliation temporarily clears metadata. Keep the last confirmed edge
  // selected until the replacement preview and its edit state arrive.
  $effect(() => {
    if (metadata?.edge && metadata.url === result) pendingEdge = metadata.edge;
  });
  const edge = $derived(metadata?.edge ?? pendingEdge);
  const initial = untrack(() => catalog.length ? model : 'lite');
  let requested = $state<string>();
  const next = $derived(requested ?? metadata?.segmenter ?? initial);
  const segmenters = $derived(catalog.filter(item => !item.refinement));
  const label = (id: string) => segmenters.find(item => item.id === id)?.label ?? id;
  let stages = $state<string[]>([]);
  let failedResult = $state<string>();
  let error = $state('');
  const failed = $derived(error && failedResult === result);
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

  async function withTimeout<T>(operation: Promise<T>, ms: number) {
    let timer: number | undefined;
    try {
      return await Promise.race([
        operation,
        new Promise<never>((_, reject) => timer = window.setTimeout(() => reject('Preview timed out. Try again.'), ms)),
      ]);
    } finally {
      clearTimeout(timer);
    }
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
    const progress = new Channel<[label: string, provisional: boolean]>();
    let provisional = false;
    progress.onmessage = ([stage, pending]) => {
      if (!current() || !running) return;
      if (provisional) stages.pop();
      provisional = pending;
      stages.push(stage);
    };
    const args = { photoId, request: id };
    const settle = (commit: boolean) => withTimeout(invoke<boolean>('accept_processing', { ...args, commit }), 5000);
    let candidate: string | undefined;
    let accepted = false;
    try {
      const ready = await invoke<boolean>('process_photo', { ...args, confirmed, edge, model: value, cpu: cpu === 'cpu', progress });
      if (!current()) return;
      if (!ready) {
        stages = [];
        return;
      }
      committing = true;
      const png = await withTimeout(invoke<ArrayBuffer>('processing_preview', args), 30000);
      if (!current()) return;
      if (!png.byteLength) throw 'Preview unavailable. Try again.';
      candidate = replacePreview(undefined, png);
      const image = new Image();
      image.src = candidate;
      await withTimeout(image.decode(), 10000);
      if (current()) accepted = await settle(true);
    } catch (reason) {
      // Keep editing and export blocked until Rust has either discarded the
      // staged ticket or confirmed that the decoded image was already committed.
      if (current()) committing = true;
      while (current()) {
        try {
          accepted = await settle(false);
          break;
        } catch {
          failedResult = result;
          error = 'Checking the active cutout…';
          await new Promise(resolve => setTimeout(resolve, 500));
        }
      }
      if (current() && !accepted) {
        failedResult = result;
        if (reason && typeof reason === 'object' && 'recovery' in reason && typeof reason.recovery === 'string'
            && 'message' in reason && typeof reason.message === 'string') {
          recovery = reason.recovery;
          error = reason.message;
        } else {
          if (!candidate) recovery = value;
          error = typeof reason === 'string' ? reason : 'Processing failed. Retry the cutout.';
        }
      }
    } finally {
      if (candidate && current() && accepted) {
        error = '';
        if (result) URL.revokeObjectURL(result);
        fresh = result = candidate;
      } else if (candidate) URL.revokeObjectURL(candidate);
      if (current()) {
        if (provisional) stages.pop();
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

<ProcessingPanel {manageModels} {catalog} model={next} {choose} bind:cpu {running} {edge}
  setEdge={mode => result ? refine(mode) : pendingEdge = mode}
  edgesLocked={!!result && !visible}
  disabled={disabled || committing || (running && protect)}>
  <Button aria-disabled={running || disabled} aria-busy={running} onclick={() => !running && choose(next)}>
    {running ? 'Processing…' : failed ? 'Retry' : result ? 'Run again' : 'Remove background'}
  </Button>
  <div role="status" class="text-center text-xs text-muted">
    {#if visible}
      <p>Showing · {visible.model ?? 'Model unknown'}{visible.device ? ' · ' + visible.device : ''}</p>
    {/if}
    {#if running || failed}
      {#each stages as stage}<p>{stage}</p>{/each}
    {/if}
    {#if running}{#if !stages.length}Waiting for processor…{/if} <progress aria-label="Processing"></progress>
    {:else if visible && !failed}<span class="complete">Cutout ready</span>{/if}
  </div>
  {#if failed}<p class="text-center text-error" role="alert">{error}</p>{/if}
  {@render controls?.()}
</ProcessingPanel>
