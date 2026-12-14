<script module lang="ts">
  export const modes = [
    ['standard', 'Standard', 'Keeps source colors and the original mask.'],
    ['clean', 'Clean edges', 'Removes color fringes on CPU without changing opacity.'],
    ['alpha', 'Soft edges', 'Blends soft outlines with Alpha Matting on CPU.'],
    ['matte', 'Fine detail', 'Refines hair and wisps. Requires local ViTMatte and CPU cleanup.'],
  ];
</script>

<script lang="ts">
  import Adjustment from './Adjustment.svelte';
  import { openModels } from './Models.svelte';
  import { replacePreview } from './preview';
  import { Channel, invoke } from '@tauri-apps/api/core';
  import { Button } from '@weedout/ui';

  let { reconcile, recovery = $bindable(), run, photoId, cpu, disabled, pending, adjusting = $bindable(), values = $bindable(),
    edge = $bindable(), result = $bindable() }: {
    reconcile: () => Promise<void>; recovery?: string; run: string | null; photoId: number; cpu: string; disabled: boolean; pending: boolean; adjusting: boolean;
    values: number[]; edge: string; result?: string;
  } = $props();

  const sliders = [
    { label: 'Sensitivity', hint: 'Raise to keep more faint detail.', unit: '%', min: -100, max: 100 },
    { label: 'Expansion', hint: 'Drag left to shrink or right to expand.', unit: 'px', min: -20, max: 20 },
    { label: 'Feather', hint: 'Soften the outline.', unit: 'px', min: 0, max: 30 },
  ] as const;

  let completed = $state<string>();
  let failedResult = $state<string>();
  let refining = $state(false);
  let error = $state('');
  let stages = $state<string[]>([]);
  let disposed = false;
  let committed: string | undefined;
  $effect(() => () => {
    disposed = true;
    if (committed && committed !== result) URL.revokeObjectURL(committed);
  });

  function display(png: ArrayBuffer, draft = false) {
    if (disposed) return;
    // Keep the last committed image available even if recovery IPC also fails.
    if (draft) committed ??= result;
    result = replacePreview(result === committed ? undefined : result, png);
    if (!draft && committed) {
      URL.revokeObjectURL(committed);
      committed = undefined;
    }
  }

  export async function refine(mode: string) {
    if (disabled || pending || adjusting || mode === edge) return;
    adjusting = refining = true;
    error = '';
    stages = [];
    if (recovery === 'matte') recovery = undefined;
    const progress = new Channel<[label: string, provisional: boolean]>();
    let provisional = false;
    const id = photoId;
    const previous = result;
    const run = stages;
    progress.onmessage = ([stage, pending]) => {
      if (disposed || photoId !== id || !refining || run !== stages) return;
      if (provisional) run.pop();
      provisional = pending;
      run.push(stage);
    };
    try {
      const png = await invoke<ArrayBuffer>('refine_photo', { photoId, edge: mode, cpu: cpu === 'cpu', progress });
      if (disposed || photoId !== id || previous !== result) return;
      edge = mode;
      display(png);
      completed = result;
    } catch (reason) {
      if (disposed || photoId !== id) return;
      if (previous !== result) return;
      refining = false;
      await reconcile();
      if (disposed || photoId !== id) return;
      failedResult = result;
      if (mode === 'matte') recovery = mode;
      error = typeof reason === 'string' ? reason : 'Refinement failed. Retry or use Clean edges.';
    } finally {
      if (!disposed && photoId === id) adjusting = refining = false;
    }
  }

  // Serialize requests. Keep each release, replacing only intermediate drag positions.
  const queue: { values: number[]; commit: boolean; cancel: boolean }[] = [];
  let running = false;
  let recovering = $state(false);
  let dragging = $state<number>();
  let baseline: number[] = [];
  function input(index: number, value: number) {
    if (dragging === undefined) baseline = [...values];
    dragging = index;
    values[index] = value;
    void adjust(false);
  }

  function cancel() {
    if (dragging === undefined) return;
    values = baseline;
    void adjust(false, true);
  }

  async function adjust(commit: boolean, cancel = false) {
    if (commit && dragging === undefined) return;
    if (commit || cancel) dragging = undefined;
    error = '';
    stages = [];
    if (recovery === 'matte') recovery = undefined;
    adjusting = true;
    const last = queue.at(-1);
    if (last && !last.commit && !last.cancel) queue.pop();
    queue.push({ values: [...values], commit, cancel });
    if (running) return;
    running = true;
    const id = photoId;
    while (queue.length && !disposed) {
      const request = queue.shift()!;
      try {
        const png = await invoke<ArrayBuffer>('adjust_photo', { photoId, ...request });
        if (disposed || photoId !== id) return;
        if (!queue.length) display(png, !request.commit && !request.cancel);
      } catch (reason) {
        if (disposed || photoId !== id) return;
        if (queue.length) continue;
        recovering = true;
        dragging = undefined;
        values = baseline;
        error = typeof reason === 'string' ? reason : 'Could not adjust edges.';
        await reconcile();
        if (committed) URL.revokeObjectURL(committed);
        committed = undefined;
      }
    }
    if (error) failedResult = result;
    recovering = false;
    running = false;
    adjusting = dragging !== undefined;
  }
</script>

<svelte:window onblur={cancel} />
<div class="text-center text-sm">
  <details>
    <summary class="cursor-pointer text-left font-semibold">Adjust mask</summary>
    <div class="mt-3 grid gap-3">
      {#each sliders as slider, i}
        <Adjustment {...slider} disabled={disabled || refining || recovering || (pending && dragging !== i)}
          value={values[i]} oninput={e => input(i, e.currentTarget.valueAsNumber)}
          onchange={() => adjust(true)} onpointerup={() => adjust(true)}
          onlostpointercapture={cancel} onpointercancel={cancel} onblur={cancel} />
      {/each}
    </div>
  </details>
  <div role="status" class="text-xs text-muted">
    {#if refining}Refining edges… {/if}
    {#if stages.length && (refining || (error && failedResult === result) || (!run && completed === result))}
      <span>Last edge run · </span><span>{stages.join(' · ')}</span>
    {/if}
  </div>
  {#if error && failedResult === result}<p role="alert" class="text-error">{error}</p>
    {#if recovery === 'matte'}
      <Button onclick={openModels}>View ViTMatte status</Button>
    {/if}
  {/if}
</div>
