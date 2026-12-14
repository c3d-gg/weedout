<script lang="ts">
  import Adjustment from './Adjustment.svelte';
  import { replacePreview } from './preview';
  import Edges, { modes } from './Edges.svelte';
  import Backdrop from './Backdrop.svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { brushPoint, sourceView, startStroke, type Cutout, type EditState, type Tool } from './stroke';
  import { untrack, type Snippet } from 'svelte';
  import { Button } from '@weedout/ui';
  import { divider, fit, fitScale, pan, zoomAt, resize, type View } from '@weedout/viewport';

  let { externalControls = false, replaceControl, reconciling = $bindable(false), recovery = $bindable(), metadata = $bindable(), adjusting = $bindable(false), cpu = "auto", original, displayed = $bindable(), result = $bindable(), name, photoId, editing = $bindable(false), disabled = false }:
    { externalControls?: boolean; replaceControl?: Snippet; reconciling?: boolean; recovery?: string; metadata?: Cutout; adjusting?: boolean; cpu?: string; original: string; displayed?: string; result?: string; name: string; photoId?: number; editing?: boolean; disabled?: boolean } = $props();
  let canvas: HTMLCanvasElement;
  let source = $state<HTMLImageElement>();
  let loaded = $state<HTMLImageElement>();
  const cutout = $derived(result ? loaded : undefined);
  let view = $state<View>();
  let split = $state(.5);
  const views = ['Cutout', 'Compare', 'Mask'] as const;
  let inspection = $state<typeof views[number]>('Cutout');
  const mask = $derived(inspection === 'Mask');
  let backdrop = $state('');
  let width = $state(0);
  let height = $state(0);
  let ratio = $state(window.devicePixelRatio);

  $effect(() => {
    const media = matchMedia(`(resolution: ${ratio}dppx)`);
    media.addEventListener('change', updateScale);
    return () => media.removeEventListener('change', updateScale);
  });

  function updateScale() {
    ratio = window.devicePixelRatio;
  }

  $effect(() => {
    if (!source || !width || !height) return;
    untrack(() => cancel());
    const photo = { width: source.naturalWidth, height: source.naturalHeight };
    const size = { width, height };
    view = untrack(() => view ? resize(view, size) : fit(photo, size));
  });

  $effect(() => {
    if (!view || !source || !width || !height) return;
    const { x, y, scale, photo } = view;
    const ctx = canvas.getContext('2d')!;
    const w = Math.round(width * ratio);
    const h = Math.round(height * ratio);
    if (canvas.width !== w) canvas.width = w;
    if (canvas.height !== h) canvas.height = h;
    ctx.setTransform(w / width, 0, 0, h / height, 0, 0);
    ctx.clearRect(0, 0, width, height);
    const edge = cutout ? inspection === 'Compare' ? split * width : 0 : width;
    function draw(image: HTMLImageElement | HTMLCanvasElement, left: number, right: number) {
      ctx.save();
      ctx.beginPath();
      ctx.rect(left, 0, right - left, height);
      ctx.clip();
      ctx.drawImage(image, x, y, photo.width * scale, photo.height * scale);
      ctx.restore();
    }
    if (edge) draw(source, 0, edge);
    if (cutout) draw(stroke?.layer ?? cutout, edge, width);
    if (cutout && mask) {
      // Keep the preview's alpha, then composite white over black within the photo.
      ctx.save();
      ctx.globalCompositeOperation = 'source-in';
      ctx.fillStyle = 'white';
      ctx.fillRect(0, 0, width, height);
      ctx.globalCompositeOperation = 'destination-over';
      ctx.fillStyle = 'black';
      ctx.fillRect(x, y, photo.width * scale, photo.height * scale);
      ctx.restore();
    }
  });

  const magnification = $derived(view ? view.scale / fitScale(view.photo, view.viewport) : 1);

  function reset() {
    if (view) view = fit(view.photo, view.viewport);
  }

  function zoom(factor: number, point = { x: width / 2, y: height / 2 }) {
    if (!view) return;
    const next = Math.min(32, Math.max(1, magnification * factor));
    view = zoomAt(view, point, next / magnification);
  }

  function keyboard(event: KeyboardEvent) {
    if (!view || drag || event.ctrlKey || event.metaKey || event.altKey) return;
    switch (event.key) {
      case '+': case '=': zoom(1.25); break;
      case '-': zoom(.8); break;
      case '0': reset(); break;
      case 'ArrowRight': view = pan(view, { x: 32, y: 0 }); break;
      case 'ArrowLeft': view = pan(view, { x: -32, y: 0 }); break;
      case 'ArrowUp': view = pan(view, { x: 0, y: -32 }); break;
      case 'ArrowDown': view = pan(view, { x: 0, y: 32 }); break;
      default: return;
    }
    event.preventDefault();
  }

  let drag = $state<{ id: number; x: number; y: number; compare: boolean }>();

  function start(event: PointerEvent, compare: boolean) {
    if (drag?.id === event.pointerId) cancel();
    if (drag || (brush && locked) || event.button !== 0) return;
    event.preventDefault();
    const target = event.currentTarget as HTMLElement;
    target.focus({ preventScroll: true });
    target.setPointerCapture(event.pointerId);
    drag = { id: event.pointerId, x: event.clientX, y: event.clientY, compare };
    if (brush && source && cutout) {
      editing = true;
      stroke = startStroke(brush, source, cutout, diameter, hardness, tool === 'restore', foreground);
      paint(event);
      const active = stroke;
      const rect = active.patchRect();
      if (rect) {
        const url = result;
        const id = photoId;
        void invoke<ArrayBuffer>('brush_patch', { photoId, rect }).catch(() => undefined).then(bytes => {
          if (disposed || id !== photoId || result !== url || stroke?.layer !== active.layer || !drag) return;
          active.supply(rect, bytes);
          stroke = { ...active };
        });
      }
    }
  }

  let editState = $state<EditState>();
  let tool = $state<Tool>('pan');
  let diameter = $state(64);
  let hardness = $state(80);
  let cursor = $state<{x: number; y: number}>();
  let stroke = $state.raw<ReturnType<typeof startStroke>>();
  let error = $state('');
  let disposed = false;
  $effect(() => () => { disposed = true; });
  const brush = $derived(view && editState && tool !== 'pan' ? sourceView(view, editState) : undefined);
  let foreground: Uint8Array | undefined;
  async function selectTool(mode: Tool) {
    if (mode === 'restore' && edge !== 'standard' && !foreground && loaded) {
      const image = loaded;
      editing = true;
      try {
        const bytes = await invoke<ArrayBuffer>('foreground_preview', { photoId });
        if (disposed || image.src !== result) return;
        if (bytes.byteLength !== image.naturalWidth * image.naturalHeight * 3) throw new Error();
        foreground = new Uint8Array(bytes);
        error = '';
      } catch {
        tool = 'pan';
        error = 'Couldn’t load foreground colors. Select Restore to retry.';
        return;
      } finally {
        if (!disposed && image.src === result) editing = false;
      }
    }
    if (mode !== 'pan' && inspection === 'Compare') inspection = 'Cutout';
    tool = mode;
  }

  let editPreview = $state<string>();
  const pending = $derived(editPreview !== result);
  const locked = $derived(disabled || editing || adjusting || pending);
  let values = $state([0, 0, 0]);
  let adjustments = $state<ReturnType<typeof Edges>>();
  export function refine(mode: string) {
    return adjustments?.refine(mode);
  }
  let edge = $state('standard');

  let failedPreview = $state<string>();
  async function retryPreview() {
    if (disabled || editing || adjusting || failedPreview !== result) return;
    await reconcile();
  }

  // The command may have committed even if its response was lost.
  let editFailure = '';
  async function reconcile() {
    const previous = result;
    const id = photoId;
    const current = () => !disposed && id === photoId && previous === result;
    reconciling = true;
    displayed = editPreview = undefined;
    metadata = undefined;
    foreground = undefined;
    stroke = undefined;
    editing = true;
    try {
      const png = await invoke<ArrayBuffer>('result_preview', { photoId });
      if (!png.byteLength) throw new Error();
      if (current()) result = replacePreview(previous, png);
    } catch {
      if (!current()) return;
      editing = false;
      failedPreview = previous;
      error = 'Couldn’t check the current cutout. Retry the preview.';
    }
  }

  function failed(image: HTMLImageElement) {
    if (disposed || image.src !== result) return;
    stroke = undefined;
    editing = false;
    failedPreview = image.src;
    error = 'Couldn’t load the preview. Retry to see the current cutout.';
  }

  async function ready(image: HTMLImageElement) {
    if (disposed || image.src !== result || loaded === image) return;
    error = editFailure;
    editFailure = '';
    failedPreview = undefined;
    metadata = undefined;
    loaded = image;
    foreground = undefined;
    stroke = undefined;
    if (photoId === undefined) return;
    try {
      const info = await invoke<EditState>('edit_state', { photoId });
      if (!disposed && image.src === result && loaded === image) {
        reconciling = false;
        displayed = result;
        metadata = { ...info, url: image.src };
        editState = info;
        editPreview = image.src;
        if (!adjusting) {
          values = info.settings;
          edge = info.edge;
          if (tool === 'restore') await selectTool(tool);
        }
      }
    } catch {
      if (disposed || image.src !== result) return;
      // Keep the active slider mounted so release or cancellation can finish.
      if (!adjusting) {
        editState = undefined;
        failedPreview = image.src;
      }
      error = 'Couldn’t load the brush. Retry the preview.';
    } finally {
      if (!disposed && image.src === result) editing = false;
    }
  }

  async function commit(action: Tool | 'undo' | 'redo' | 'reset') {
    const previous = result;
    const id = photoId;
    editing = true;
    error = '';
    try {
      const png = await invoke<ArrayBuffer>('edit_photo', { photoId, action, brush: [diameter, hardness], points: stroke?.points ?? [] });
      if (disposed || id !== photoId || previous !== result) return;
      result = replacePreview(result, png);
    } catch (reason) {
      if (disposed || id !== photoId || previous !== result) return;
      editFailure = typeof reason === 'string' ? reason : 'Couldn’t confirm this edit. Check the current cutout.';
      await reconcile();
    }
  }

  function paint(event: PointerEvent) {
    const rect = canvas.getBoundingClientRect();
    cursor = { x: event.clientX - rect.left, y: event.clientY - rect.top };
    if (stroke && drag?.id === event.pointerId) {
      stroke.add(cursor);
      stroke = { ...stroke };
    }
  }

  function cancel(event?: PointerEvent) {
    if (!drag || (event && event.pointerId !== drag.id)) return;
    drag = undefined;
    cursor = undefined;
    stroke = undefined;
    editing = false;
  }

  $effect(() => {
    if (disabled) untrack(() => cancel());
  });

  function stop(event: PointerEvent) {
    if (drag?.id !== event.pointerId) return;
    if (stroke) {
      paint(event);
      void commit(tool);
    }
    drag = undefined;
  }

  function move(event: PointerEvent) {
    if (drag?.id === event.pointerId && !(event.buttons & 1)) return cancel(event);
    if (brush && (!drag || drag.id === event.pointerId)) return paint(event);
    if (!drag || drag.id !== event.pointerId || !view || !width) return;
    if (drag.compare) {
      split = divider(event.clientX - canvas.getBoundingClientRect().left, width);
    } else {
      view = pan(view, { x: event.clientX - drag.x, y: event.clientY - drag.y });
    }
    drag.x = event.clientX;
    drag.y = event.clientY;
  }

  // The editor renders these in Processing. Standalone viewports keep them inline.
  export function controls() { return corrections; }
</script>

{#snippet corrections()}
  {#if cutout}<Backdrop bind:backdrop />{/if}
  {#if editState}
    <div class="grid min-w-0 gap-2">
      <div role="group" aria-label="Painting tools" class="views w-full">
        {#each ['pan', 'erase', 'restore'] as mode}
          <button class="flex-1" aria-pressed={tool === mode}
            disabled={locked || !!drag} onclick={() => selectTool(mode as Tool)}>
            {mode[0].toUpperCase() + mode.slice(1)}
          </button>
        {/each}
      </div>
      {#if brush}
        <Adjustment label="Diameter" hint="Brush width in the original image." unit="px"
          min="1" max="500" value={diameter} aria-valuetext={diameter + " source pixels"} disabled={locked || !!drag}
          oninput={event => diameter = event.currentTarget.valueAsNumber} />
        <Adjustment label="Hardness" hint="Higher values give a firmer brush edge." unit="%"
          min="0" max="100" value={hardness} disabled={locked || !!drag}
          oninput={event => hardness = event.currentTarget.valueAsNumber} />
      {/if}
      <Button variant="ghost" title="Clear brush corrections and reset sliders"
        disabled={locked || !!drag || !editState.reset} onclick={() => commit('reset')}>Reset Mask</Button>
    </div>
  {/if}
  {#if editState && photoId !== undefined}
    <Edges bind:this={adjustments} {reconcile} bind:recovery run={editState.run} {photoId} {cpu} {pending} bind:adjusting bind:values bind:edge bind:result disabled={disabled || editing || !!drag} />
  {/if}
{/snippet}

<svelte:window onresize={updateScale} onblur={() => cancel()} />
<div class="viewport grid min-w-0 grid-rows-[auto_minmax(8rem,1fr)_auto_auto] gap-2">
  <div role="group" aria-label="View" class="views">
    {#each views as mode}
      <button aria-pressed={inspection === mode} disabled={!cutout || locked || !!drag}
        onclick={() => {
          if (mode === 'Compare') tool = 'pan';
          inspection = mode;
        }}>{mode}</button>
    {/each}
  </div>
  <div role="group" aria-label="Inspect photo" class="stage relative min-h-0 min-w-0 touch-none select-none overflow-hidden"
    style:background={cutout && backdrop || undefined}
    onpointermove={move} onpointerup={stop} onpointercancel={cancel} onlostpointercapture={cancel}>
    <img class="sr-only" src={original} alt={cutout ? '' : name} onload={e => {
      view = undefined;
      source = e.currentTarget as HTMLImageElement;
    }} />
    {#key result}
      {#if result}
        <img class="sr-only" src={result} alt={cutout ? name : ''}
          onload={e => ready(e.currentTarget as HTMLImageElement)}
          onerror={e => failed(e.currentTarget as HTMLImageElement)} />
      {/if}
    {/key}
    {#if brush && cursor && (!locked || drag)}
      {@const [x, y] = brushPoint(brush, cursor, diameter)}
      <!-- A box-shadow ring stalls WebView2's first brush raster. -->
      <div class="pointer-events-none absolute z-10 -translate-x-1/2 -translate-y-1/2 rounded-full outline outline-1 outline-white after:absolute after:-inset-px after:rounded-full after:outline after:outline-1 after:outline-black"
        role="img" aria-label="Brush footprint" style:left={brush.x + x * brush.scale + 'px'} style:top={brush.y + y * brush.scaleY + 'px'}
        style:width={diameter * brush.scale + 'px'} style:height={diameter * brush.scaleY + 'px'}></div>
    {/if}
    <canvas class:revealed={!!cutout} onpointerleave={() => cursor = undefined} class="absolute inset-0 size-full" tabindex="0"
      aria-label="{cutout && mask ? 'Mask' : 'Photo'} viewport. Arrows to pan, plus and minus to zoom, 0 to fit."
      onpointerdown={event => start(event, false)} style:cursor={brush ? locked && !drag ? 'wait' : 'none' : drag ? 'grabbing' : 'grab'}
      onkeydown={keyboard} onwheel={event => {
        event.preventDefault();
        if (!drag) zoom(2 ** (-event.deltaY / 400), { x: event.offsetX, y: event.offsetY });
      }} bind:this={canvas} bind:clientWidth={width} bind:clientHeight={height}></canvas>
    {#if cutout && inspection === 'Compare'}
      {#if split * width > 80}
        <span class="pointer-events-none absolute top-1 left-1 rounded bg-stage/80 px-2 py-1 text-xs">Original</span>
      {/if}
      {#if (1 - split) * width > 80}
        <span class="pointer-events-none absolute top-1 right-1 rounded bg-stage/80 px-2 py-1 text-xs">Cutout</span>
      {/if}
      <div class="pointer-events-none absolute inset-y-0 w-px bg-ink outline outline-1 outline-black" style:left={split * 100 + '%'}></div>
      <div class="handle" style:left={'clamp(16px, ' + split * 100 + '%, 100% - 16px)'}>
        ‹ ›
        <input class="absolute inset-0 size-full cursor-ew-resize opacity-0"
          type="range" aria-label="Original background" min="0" max="1" step=".01" bind:value={split}
          aria-valuetext={Math.round(split * 100) + '% original'} onpointerdown={event => start(event, true)} />
      </div>
    {/if}
  </div>
  <div role="group" aria-label="Canvas controls" class="tools">
    {#if editState}
      <Button variant="ghost" aria-keyshortcuts="Control+Z" title="Undo (Ctrl+Z)"
        disabled={locked || !!drag || !editState.undo} onclick={() => commit('undo')}>Undo</Button>
      <Button variant="ghost" aria-keyshortcuts="Control+Y" title="Redo (Ctrl+Y)"
        disabled={locked || !!drag || !editState.redo} onclick={() => commit('redo')}>Redo</Button>
    {/if}
    <Button variant="ghost" aria-label="Zoom out" onclick={() => zoom(.8)}>−</Button>
    <span class="w-14 text-center tabular-nums">{Math.round(magnification * 100)}%</span>
    <Button variant="ghost" aria-label="Zoom in" onclick={() => zoom(1.25)}>+</Button>
    <Button variant="ghost" onclick={reset}>Fit</Button>
    {@render replaceControl?.()}
  </div>
  {#if !externalControls}{@render corrections()}{/if}
  <div class="text-center text-sm">
    {#if error}<p role="alert" class="text-error">{error}</p>{/if}
    {#if failedPreview && failedPreview === result}
      <Button disabled={disabled || editing || adjusting} onclick={retryPreview}>Retry preview</Button>
    {/if}
  </div>
  {#if metadata && metadata.url === result}
    <p class="text-center text-xs text-muted">{metadata.width} × {metadata.height} px · {metadata.run ?? 'Saved cutout · ' + modes.find(([id]) => id === metadata?.edge)?.[1]}</p>
  {/if}
</div>

<style>
  .viewport, :global(.editor-panel) {
    --checker: conic-gradient(#1e2524 25%, #384341 0 50%, #1e2524 0 75%, #384341 0);
  }
  .views, .tools {
    display: flex;
    align-items: center;
    justify-content: center;
    justify-self: center;
    flex-wrap: wrap;
    padding: 3px;
    border: 1px solid var(--color-line);
    border-radius: 13px;
    background: var(--color-panel);
    font-size: 13px;
  }
  .tools :global(.control) { padding: 5px 10px; font-size: 13px; }
  .views { line-height: 20px; }
  @media (max-width: 420px) {
    .tools :global(.control) { padding-inline: 6px; }
  }
  .views button { padding: 6px 14px; border-radius: 8px; color: var(--color-muted); }
  .views button:enabled:hover { cursor: pointer; color: white; }
  .views [aria-pressed=true] { background: #343339; color: #d3c7ff; font-weight: 600; }
  .views button:disabled { opacity: .55; }
  .stage { background: var(--checker) 0 0 / 24px 24px; }
  canvas:focus-visible { outline-offset: -4px; }
  /* Keep the accent visible over matching pixels without resizing the canvas. */
  .stage:has(canvas:focus-visible)::after {
    content: '';
    position: absolute;
    inset: 0;
    pointer-events: none;
    border: 2px solid black;
  }
  .handle {
    position: absolute;
    top: 50%;
    transform: translate(-50%, -50%);
    display: grid;
    place-content: center;
    width: 32px;
    height: 32px;
    border-radius: 50%;
    color: var(--color-stage);
    background: var(--color-ink);
    box-shadow: 0 0 0 1px black;
    font-weight: bold;
  }
  .handle:focus-within, .handle:hover { background: var(--color-accent); }
  .handle:focus-within { box-shadow: 0 0 0 2px black, 0 0 0 4px white; }
</style>
