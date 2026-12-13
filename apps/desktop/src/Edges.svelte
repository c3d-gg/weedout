<script module lang="ts">
  export const modes = [
    ['standard', 'Standard', 'Fastest. Keeps source colors and the original mask. No extra model.'],
    ['clean', 'Decontaminate', 'Default. CPU cleanup removes color fringes without changing opacity. No extra model.'],
    ['alpha', 'Alpha Matting', 'Slower CPU refinement for soft edges, followed by color cleanup. No extra model.'],
    ['matte', 'ViTMatte', 'Runs the optional ViTMatte model on GPU or CPU, then cleans colors on CPU. Speed depends on your device.'],
  ];
</script>

<script lang="ts">
  import { openModels } from './Models.svelte';
  import { replacePreview } from './preview';
  import { Channel, invoke } from '@tauri-apps/api/core';
  import { Button } from '@weedout/ui';

  let { recovery = $bindable(), run, photoId, cpu, disabled, pending, adjusting = $bindable(), values = $bindable(),
    edge = $bindable(), result = $bindable() }: {
    recovery?: string; run: string | null; photoId: number; cpu: string; disabled: boolean; pending: boolean; adjusting: boolean;
    values: number[]; edge: string; result?: string;
  } = $props();

  const sliders = [
    { label: 'Sensitivity', min: -100, max: 100 },
    { label: 'Expansion', min: -20, max: 20 },
    { label: 'Feather', min: 0, max: 30 },
  ];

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

  async function refine(mode: string) {
    adjusting = refining = true;
    error = '';
    stages = [];
    if (recovery === 'matte') recovery = undefined;
    const progress = new Channel<[label: string, provisional: boolean]>();
    let provisional = false;
    const id = photoId;
    const run = stages;
    progress.onmessage = ([stage, pending]) => {
      if (disposed || photoId !== id || !refining || run !== stages) return;
      if (provisional) run.pop();
      provisional = pending;
      run.push(stage);
    };
    try {
      const png = await invoke<ArrayBuffer>('refine_photo', { photoId, edge: mode, cpu: cpu === 'cpu', progress });
      if (disposed || photoId !== id) return;
      edge = mode;
      display(png);
      completed = result;
    } catch (reason) {
      if (disposed || photoId !== id) return;
      failedResult = result;
      if (mode === 'matte') recovery = mode;
      error = typeof reason === 'string' ? reason : 'Refinement failed. Retry or use Decontaminate.';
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
        // A commit may have succeeded before its response failed. Reload the
        // current image so PhotoViewport also reads its authoritative edit_state.
        try {
          const png = await invoke<ArrayBuffer>('result_preview', { photoId });
          if (disposed || photoId !== id) return;
          if (!queue.length) display(png);
        } catch {
          if (disposed || photoId !== id) return;
          if (!queue.length && committed) {
            if (result) URL.revokeObjectURL(result);
            result = committed;
            committed = undefined;
          }
        }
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
    <summary class="cursor-pointer text-muted">Edges</summary>
    <div class="flex flex-wrap items-center justify-center gap-2">
      {#each modes as [mode, label, description]}
        <Button title={description} aria-describedby={"edge-" + mode} variant={edge === mode ? 'default' : 'ghost'} aria-pressed={edge === mode}
          disabled={disabled || pending || adjusting || edge === mode} onclick={() => refine(mode)}>{label}</Button>
        <span id={"edge-" + mode} class="sr-only">{description}</span>
      {/each}
      {#each sliders as {label, min, max}, i}
        <label class="grid tabular-nums text-xs">
          {label} {values[i]}
          <input type="range" class="w-28" aria-label={label} {min} {max} disabled={disabled || refining || recovering || (pending && dragging !== i)}
            value={values[i]} oninput={e => input(i, e.currentTarget.valueAsNumber)}
            onchange={() => adjust(true)} onpointerup={() => adjust(true)}
            onlostpointercapture={cancel} onpointercancel={cancel} onblur={cancel} />
        </label>
      {/each}
    </div>
    <p class="text-xs text-muted">{modes.find(([mode]) => mode === edge)?.[2]}</p>
  </details>
  <div role="status" class="text-xs text-muted">
    {#if refining}Refining edges… {/if}
    {#if stages.length && (refining || (error && failedResult === result) || (!run && completed === result))}
      <span>Last edge run · </span><span>{stages.join(' · ')}</span>
    {/if}
  </div>
  {#if error && failedResult === result}<p role="alert" class="text-error">{error}</p>
    {#if recovery === 'matte'}
      <Button onclick={openModels}>Set up ViTMatte</Button>
    {/if}
  {/if}
</div>
