<script lang="ts">
  import type { Cutout } from './stroke';
  import { replacePreview } from './preview';
  import { listen } from '@tauri-apps/api/event';
  import { invoke, isTauri } from '@tauri-apps/api/core';
  import { onMount, tick } from 'svelte';
  import { Button } from '@weedout/ui';
  import PhotoViewport from './PhotoViewport.svelte';
  import Models, { openModels, type Entry as ModelEntry } from './Models.svelte';
  import Header from './Header.svelte';
  import { modes } from './Edges.svelte';
  import { offlineSetup } from './Acceleration.svelte';
  import Tour from './Tour.svelte';
  import Export from './Export.svelte';
  import Storage from './Storage.svelte';
  import Preferences, { type UpdateService } from './Preferences.svelte';
  import ProcessingPanel from './ProcessingPanel.svelte';
  import Processing from './Processing.svelte';
  import Library, { type Entry } from './Library.svelte';
  import Recent from './Recent.svelte';
  import illustration from './landscape.svg?no-inline';

  let { updates }: { updates?: UpdateService } = $props();
  let viewport = $state<ReturnType<typeof PhotoViewport>>();
  let welcome = $state(!localStorage.getItem('processing.model') && !localStorage.getItem('tour.seen'));
  function dismissWelcome() {
    welcome = false;
    localStorage.setItem('tour.seen', 'true');
  }
  function startWelcomeTour() {
    // Opening the dialog removes the welcome card. Restore focus to its persistent trigger.
    const trigger = document.querySelector<HTMLButtonElement>('[data-quick-tour]');
    trigger?.focus({ preventScroll: true });
    trigger?.click();
  }
  const savedEdge = localStorage.getItem('processing.edge');
  let defaultEdge = $state(modes.find(([id]) => id === savedEdge)?.[0] ?? 'clean');
  $effect(() => localStorage.setItem('processing.edge', defaultEdge));
  let preferences: ReturnType<typeof Preferences>;
  let model = $state(localStorage.getItem('processing.model') || 'lite');
  $effect(() => localStorage.setItem('processing.model', model));
  let device = $state(localStorage.getItem('processing.device') === 'cpu' ? 'cpu' : 'auto');
  let preloadStatus = $state('');
  $effect(() => localStorage.setItem('processing.device', device));
  let catalog = $state<ModelEntry[]>([]);
  const readiness = $derived.by(() => {
    const selected = catalog.find(item => item.id === model);
    if (!selected) return 'Model status unavailable';
    const required = defaultEdge === 'matte' ? [selected, catalog.find(item => item.id === 'matte')] : [selected];
    if (required.some(item => !item || item.info?.[2] === 'missing')) return 'Model needed';
    if (required.some(item => item?.checkFailed && !item.info)) return 'Model status unavailable';
    if (required.some(item => !item?.info)) return 'Checking models…';
    return required.every(item => item?.info?.[2] === 'verified') ? 'Ready to import' : 'Check models';
  });
  let fallback = $state<ModelEntry>();
  function chooseModel(id: string) {
    model = id;
    fallback = undefined;
  }
  async function loadCatalog() {
    const entries = await invoke<ModelEntry[]>('model_catalog');
    // Keep the checked entries shared with an in-flight download, including
    // catalog requests that were started before the download.
    if (offlineSetup.running || offlineSetup.single) return catalog;
    if (!entries.some(item => !item.refinement)) throw new Error('Missing segmenters');
    catalog = entries;
    if (!entries.some(item => !item.refinement && item.id === model)) {
      fallback = entries.find(item => !item.refinement && item.id === 'lite')
        ?? entries.find(item => !item.refinement)!;
      model = fallback.id;
    }
    return catalog;
  }
  const validated = loadCatalog().catch(() => undefined);

  onMount(async () => {
    await validated;
    if (localStorage.getItem('processing.preload') !== 'true') return;
    if (!catalog.length) {
      preloadStatus = 'Catalog unavailable. Preload skipped. Retry in Models.';
      return;
    }
    preloadStatus = 'Preloading model…';
    invoke<string>('preload_model', { model, cpu: device === 'cpu' })
      .then(label => preloadStatus = 'Preloaded · ' + label)
      .catch(() => preloadStatus = 'Preload failed. Open Models to install or repair the selected model, then retry processing.');
  });

  let picker: HTMLInputElement;
  let replacement = $state<HTMLInputElement>();
  let photo = $state<{ id: number; url: string; metadata?: Cutout; recovery?: string; result?: string; displayed?: string; name: string; saved: boolean; editing: boolean; reconciling: boolean; running: boolean }>();
  let libraryOpen = $state(false);
  let libraryTrigger = '';
  function openLibrary(event: MouseEvent) {
    libraryTrigger = (event.currentTarget as HTMLElement).id;
    error = '';
    libraryOpen = true;
  }
  async function closeLibrary() {
    libraryOpen = false;
    error = '';
    await tick();
    (document.getElementById(libraryTrigger) ?? document.getElementById('library'))?.focus();
  }

  let home = $state(true);
  let dragging = $state(false);
  let adjusting = $state(false);
  let exporting = $state(false);
  let busy = $state(false);
  let error = $state('');

  type Status = [string, string];
  let retain = $state(localStorage.getItem('library.retain') === 'true');
  $effect(() => localStorage.setItem('library.retain', String(retain)));
  let entries = $state<Entry[]>([]);
  let libraryError = $state('');
  let status = $state<Status>(['empty', '']);
  let notice: HTMLDialogElement;
  let warning = $state('');
  let allowDiscard = $state(false);

  let generation = 0;
  async function refreshLibrary() {
    const request = ++generation;
    try {
      const items = await invoke<Entry[]>('library_entries');
      if (request !== generation) return;
      entries = items;
      libraryError = '';
    } catch {
      if (request !== generation) return;
      entries = [];
      libraryError = 'Can’t read Library. Check storage and permissions.';
    }
  }

  async function removeSaved(id: string) {
    const detached = await invoke<boolean>('remove_project', { id });
    if (detached && photo) {
      ++check;
      photo.saved = false;
      status = ['empty', ''];
    }
    await refreshLibrary();
  }

  let check = 0;
  let saveFeedback = $state<HTMLSpanElement>();
  async function saveToLibrary(event: MouseEvent) {
    if (!photo || photo.saved || busy) return;
    const trigger = event.currentTarget;
    busy = true;
    error = '';
    try {
      await invoke('save_to_library', { photoId: photo.id, name: photo.name });
      photo.saved = true;
      status = ['saving', 'Saving to Library…'];
      await tick();
      if (!home && (document.activeElement === trigger || document.activeElement === document.body))
        saveFeedback?.focus();
      // The worker may already have emitted its completion event.
      void checkSave();
    } catch (reason) {
      error = typeof reason === 'string' ? reason : 'Couldn’t start saving. Try again.';
    } finally {
      busy = false;
    }
  }

  async function checkSave(retry = false) {
    if (!photo?.saved) return;
    const request = ++check;
    try {
      if (retry) await invoke('retry_save');
      const current = await invoke<Status>('save_status');
      if (request !== check) return;
      status = current;
      if (current[0] === 'safe') await refreshLibrary();
    } catch {
      if (request === check) status = ['failed', 'Couldn’t check the save. Retry before closing.'];
    }
  }

  function showNotice(message: string, discard = false) {
    warning = message;
    allowDiscard = discard;
    notice.returnValue = '';
    notice.showModal();
    return new Promise<boolean>(resolve => {
      notice.onclose = () => {
        closeBlocked = false;
        resolve(notice.returnValue === 'discard');
      };
    });
  }

  async function permission(): Promise<boolean | undefined> {
    if (notice.open) return;
    if (photo?.editing || adjusting || exporting) {
      await showNotice(exporting ? 'Wait for export to finish.' : 'Finish the current edit first.');
      return;
    }
    if (!photo) return false;
    const [state, message] = await invoke<Status>('document_status');
    if (state === 'safe' || state === 'empty') return false;
    if (state === 'private' || state === 'failed') {
      if (await showNotice(state === 'private' ? message : message + ' Discard unsaved changes?', true)) return true;
    } else await showNotice(message);
  }

  let closePending = $state(false);
  const openingPhoto = $derived(busy && !closePending);
  let closeBlocked = $state(false);
  async function requestClose() {
    if (closePending) return;
    if (busy) {
      closeBlocked = true;
      return;
    }
    closeBlocked = false;
    closePending = true;
    busy = true;
    try {
      const discard = await permission();
      if (discard !== undefined) await invoke('close_document', { discard });
    } catch (reason) {
      await showNotice(typeof reason === 'string' ? reason : 'Couldn’t close. Try again.');
    } finally {
      closePending = false;
      busy = false;
    }
  }

  onMount(() => {
    if (!isTauri()) return;
    void refreshLibrary();
    const saves = listen('save-changed', () => void checkSave());
    const unlisten = listen('request-close', requestClose);
    const hover = listen<boolean>('native-hover', ({ payload }) => dragging = payload && canImport());
    const inputs = listen<NativeInput>('native-input', ({ payload }) => {
      dragging = false;
      const allowed = canImport() && (!payload.paste || !editable(document.activeElement));
      if (allowed && !payload.error) {
        void replace(payload);
      } else {
        if (allowed && payload.error) error = payload.error;
        void invoke('release_input', { token: payload.token });
      }
    });
    let mounted = true;
    if (nativeLinux) void Promise.all([hover, inputs]).then(() => {
      if (mounted) inputReady = true;
    });
    return () => {
      mounted = false;
      if (inputReady) void invoke('input_enabled', { dropEnabled: false, pasteEnabled: false });
      for (const listener of [hover, inputs, saves, unlisten]) void listener.then(stop => stop());
    };
  });

  const nativeLinux = isTauri() && navigator.platform.startsWith('Linux');
  let inputReady = $state(false);
  $effect(() => {
    if (!inputReady) return;
    let previous: { dropEnabled: boolean; pasteEnabled: boolean } | undefined;
    function sync() {
      const dropEnabled = canImport();
      const pasteEnabled = dropEnabled && !editable(document.activeElement);
      if (previous?.dropEnabled === dropEnabled && previous.pasteEnabled === pasteEnabled) return;
      previous = { dropEnabled, pasteEnabled };
      if (!dropEnabled) dragging = false;
      void invoke('input_enabled', previous);
    }
    const observer = new MutationObserver(sync);
    observer.observe(document.body, { subtree: true, childList: true, attributeFilter: ['open', 'role'] });
    document.addEventListener('focusin', sync);
    document.addEventListener('focusout', sync);
    sync();
    return () => {
      document.removeEventListener('focusin', sync);
      document.removeEventListener('focusout', sync);
      observer.disconnect();
    };
  });

  function canImport() {
    // Track both Svelte dependencies even while a dialog is open.
    const opening = busy;
    return home && !opening && !notice.open && !document.querySelector('[role="dialog"], dialog[open]');
  }

  function shortcut(event: KeyboardEvent) {
    if (event.defaultPrevented || event.isComposing || event.altKey || event.shiftKey ||
        event.metaKey || document.querySelector('[role="dialog"], dialog[open]')) return;
    const key = event.key.toUpperCase();
    if (event.ctrlKey && (key === 'M' || key === 'O' || (!home && ['S', 'Z', 'Y'].includes(key)))) {
      event.preventDefault();
      if (!event.repeat) {
        if (key === 'M') return openModels();
        const trigger = document.querySelector<HTMLButtonElement>(`button[aria-keyshortcuts="Control+${key}"]`);
        trigger?.click();
      }
    } else if (libraryOpen && event.key === 'Escape' && event.target === document.getElementById('back-home')) {
      document.getElementById('back-home')?.click();
    } else if (!home && event.key === 'Escape' && !event.ctrlKey && !event.repeat &&
               !(event.target instanceof HTMLSelectElement)) {
      document.getElementById('home')?.click();
    }
  }

  function drag(event: DragEvent) {
    event.preventDefault();
    dragging = canImport();
    if (event.dataTransfer) event.dataTransfer.dropEffect = dragging ? 'copy' : 'none';
  }

  function drop(event: DragEvent) {
    event.preventDefault();
    dragging = false;
    if (!canImport()) return;
    const files = event.dataTransfer?.files;
    if (files?.length) open(files);
    else error = 'Drop a JPEG, PNG or WebP file.';
  }

  function editable(target: EventTarget | null) {
    return target instanceof HTMLTextAreaElement ||
      (target instanceof HTMLInputElement &&
        ['text', 'search', 'email', 'url', 'tel', 'password', 'number'].includes(target.type)) ||
      (target instanceof HTMLElement && target.isContentEditable);
  }

  function paste(event: ClipboardEvent) {
    if (!canImport() || editable(event.target) || (nativeLinux && !event.isTrusted)) return;
    event.preventDefault();
    const files = event.clipboardData?.files;
    if (files?.length) open(files);
    else error = 'No photo found. Copy an image, then press Ctrl+V.';
  }

  async function navigate(toHome: boolean) {
    libraryOpen = false;
    home = toHome;
    error = '';
    await tick();
    document.getElementById(home ? 'resume' : 'home')?.focus();
  }

  async function open(files: FileList | null) {
    if (!canImport() || !files?.length) return;
    if (files.length !== 1) {
      error = 'Choose one photo at a time.';
      return;
    }
    await openFile(files[0]);
  }

  async function openFile(file: File) {
    if (file.size === 0) {
      error = 'Empty file. Choose a JPEG, PNG or WebP photo.';
      return;
    }
    if (file.size > 64 * 1024 * 1024) {
      error = 'Choose a photo up to 64 MiB.';
      return;
    }
    await replace(file);
  }

  let previewFailed = $state(false);
  let loadingPreview = $state(false);
  async function loadResult(id: number) {
    loadingPreview = true;
    try {
      const result = await invoke<ArrayBuffer>('result_preview', { photoId: id });
      if (photo?.id !== id) return;
      if (result.byteLength) photo.result = replacePreview(photo.result, result);
      previewFailed = false;
    } catch {
      if (photo?.id === id) previewFailed = true;
    } finally {
      if (photo?.id === id) loadingPreview = false;
    }
  }

  type NativeInput = { token: number; name: string; paste: boolean; error?: string };
  async function replace(file: File | Entry | NativeInput) {
    if (busy) return;
    const trigger = document.activeElement;
    closeBlocked = false;
    busy = true;
    error = '';
    try {
      const discard = await permission();
      if (discard === undefined) return;
      const id = (photo?.id ?? 0) + 1;
      await validated;
      const saved = 'id' in file || retain;
      const headers: Record<string, string> = { 'x-photo-id': String(id) };
      if (discard) headers['x-discard'] = 'yes';
      if (saved) headers['x-library-name'] = JSON.stringify(file.name).replace(/[^ -~]/g,
        c => '\\u' + c.charCodeAt(0).toString(16).padStart(4, '0'));
      if ('token' in file) headers['x-native-input'] = String(file.token);
      const png = 'id' in file
        ? await invoke<ArrayBuffer>('reopen_project', { photoId: id, id: file.id, discard })
        : await invoke<ArrayBuffer>('open_photo', 'token' in file ? new ArrayBuffer(0) : await file.arrayBuffer(), { headers });
      ++check;
      status = saved ? ['checking', 'Checking save…'] : ['empty', ''];
      if (photo?.result) URL.revokeObjectURL(photo.result);
      photo = { id, url: replacePreview(photo?.url, png), name: file.name,
        saved, editing: false, reconciling: false, running: false };
      previewFailed = loadingPreview = false;
      void checkSave();
      if ('id' in file) await loadResult(id);
      await navigate(false);
    } catch (reason) {
      error = typeof reason === 'string' ? reason : 'Couldn’t read this photo. Try another file.';
    } finally {
      if ('token' in file) void invoke('release_input', { token: file.token });
      busy = false;
      await tick();
      if (trigger instanceof HTMLElement &&
          (document.activeElement === document.body || notice.contains(document.activeElement))) trigger.focus();
    }
  }
</script>

<svelte:window onkeydown={shortcut} onpaste={paste} ondragover={drag} ondragleave={(event) => { if (!event.relatedTarget) dragging = false; }} ondrop={drop} />

<dialog bind:this={notice} aria-label="Before leaving" aria-describedby="warning" class="m-auto w-[min(24rem,100%-2rem)] max-h-[calc(100dvh-2rem)] overflow-auto rounded-xl bg-panel p-5 text-ink backdrop:bg-black/50">
  <p id="warning">{warning}</p>
  {#if closeBlocked}<p role="alert">Finish this choice, then try closing again.</p>{/if}
  <form method="dialog" class="mt-4 flex justify-end gap-4">
    <Button type="submit">{allowDiscard ? 'Keep editing' : 'OK'}</Button>
    {#if allowDiscard}<Button type="submit" variant="ghost" value="discard"><span class="text-error">Discard</span></Button>{/if}
  </form>
</dialog>

{#snippet saveState()}
  {#if photo?.saved}
    {#if status[0] === 'failed'}
      <span role="alert" class="text-error">{status[1]} <button class="underline" onclick={() => checkSave(true)}>Retry save</button></span>
    {:else}
      <span role="status" tabindex="-1" bind:this={saveFeedback} class="shrink-0 text-muted">{status[0] === 'safe' ? 'Saved to Library' : status[1]}</span>
    {/if}
  {:else}<span class="shrink-0 text-muted">Private · in memory only</span>{/if}
{/snippet}

{#snippet tour(replay = false)}
  <Tour {replay} {retain} {device} {loadCatalog} onstart={dismissWelcome} bind:model={() => model, chooseModel} />
{/snippet}
<Header {tour} {readiness} manageModels={() => preferences.manageModels()} {home} disabled={exporting || adjusting || !!photo?.editing} goHome={() => navigate(true)} />
{#if closeBlocked && !busy}
  <p role="alert" class="text-center">Weedout stayed open while opening a photo. Try closing again.</p>
{/if}
<input hidden type="file" accept="image/jpeg,image/png,image/webp" bind:this={picker}
  onchange={() => { open(picker.files); picker.value = ''; }} />
{#if home && libraryOpen}
  {#if dragging}
    <p role="status" class="pointer-events-none fixed inset-x-0 top-14 z-30 mx-auto w-fit rounded-xl border border-accent bg-panel px-4 py-2 text-ink">Release to open</p>
  {/if}
  <Library {entries} {busy} {replace} refresh={refreshLibrary} back={closeLibrary} remove={removeSaved}
    message={libraryError || error} select={() => picker.click()} {retain} />
{:else if home}
  <main class="home">
    <section class="hero drop-target" class:dragging>
      <img class="illustration" src={illustration} alt="" />
      <h1 class="text-3xl font-semibold tracking-tight">Remove a background</h1>
      {#if dragging}
        <p>Release to open</p>
      {:else}
        <p class="text-[15px] text-muted">Drop an image or press <kbd>Ctrl</kbd> + <kbd>V</kbd> to paste</p>
      {/if}
      <Button id="select-image" aria-keyshortcuts="Control+O" title="Select image (Ctrl+O)" class="mt-2 rounded-xl px-6 py-3 text-[15px]" disabled={busy} aria-busy={busy} onclick={() => picker.click()}>
        <svg aria-hidden="true" width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M12 16V3m-5 5 5-5 5 5M4 15v4q0 2 2 2h12q2 0 2-2v-4"/>
        </svg>
        {busy ? 'Opening…' : 'Select image'}
      </Button>
      <label class="flex items-center gap-2 text-xs text-muted">
        <input type="checkbox" bind:checked={retain} disabled={busy} title="Save new photos and edits to Library" class="accent-accent" />
        <span class="sr-only">Save new photos and edits to Library</span>
        {retain ? 'Saving to Library' : 'Private · only in memory'}
      </label>
      <p class="text-xs tracking-wide text-muted">JPEG · PNG · WebP</p>
      {#if welcome && !photo && !entries.length}
        <section aria-label="Welcome" class="mt-3 grid gap-2 rounded-xl border border-line bg-panel px-4 py-3">
          <strong>New to Weedout?</strong>
          <p class="text-muted">Take a quick tour and choose models for your PC.</p>
          <div class="flex flex-wrap justify-center gap-3">
            <button class="cursor-pointer rounded p-1 font-semibold text-accent hover:underline"
              onclick={startWelcomeTour}>Get started</button>
            <button class="cursor-pointer rounded p-1 text-muted hover:underline"
              onclick={() => { dismissWelcome(); document.getElementById('select-image')?.focus(); }}>Skip for now</button>
          </div>
        </section>
      {/if}
      {#if error}<p role="alert" class="text-sm text-error">{error}</p>{/if}
      {#if entries.length}
        <div class="mt-6 flex max-w-full flex-wrap items-center justify-center gap-5">
          <div role="group" aria-label="Recent images" class="stack relative flex">
            {#each entries.slice(0, 5) as entry (entry.id)}
              <Recent {entry} {busy} {replace} />
            {/each}
          </div>
          <button id="view-library" class="rounded py-1 font-semibold text-lavender hover:underline" disabled={busy} onclick={openLibrary}>View library <span aria-hidden="true">→</span></button>
        </div>
      {/if}
      {#if photo}
        <Button id="resume" disabled={busy} variant="ghost" class="mt-3 max-w-full border border-line bg-panel text-left" onclick={() => navigate(false)}>
          <img class="size-10 rounded object-contain" src={photo.url} alt="" />
          <span class="min-w-0"><span class="block text-ink">Resume edit</span><span class="block truncate font-normal">{photo.saved ? photo.name : 'Private photo'}</span></span>
        </Button>
        {@render saveState()}
      {/if}
    </section>
    <ProcessingPanel home manageModels={() => preferences.manageModels()} edge={defaultEdge} setEdge={value => defaultEdge = value}
      {catalog} {model} choose={chooseModel} bind:cpu={device} disabled={busy}>
      {#if fallback}
        <p role="status" class="text-xs text-muted">Preferred model unavailable. New photos use {fallback.label}. Choose another in Models.</p>
      {/if}
      {#if preloadStatus}<p role="status" class="text-xs text-muted">{preloadStatus}</p>{/if}
    </ProcessingPanel>
  </main>
{/if}
{#if photo}
  {#key photo.url}
    <div hidden={home}>
      <main class="editor">
        <PhotoViewport externalControls bind:this={viewport} bind:reconciling={photo.reconciling} bind:recovery={photo.recovery} bind:metadata={photo.metadata} photoId={photo.id} original={photo.url} bind:displayed={photo.displayed} bind:result={photo.result} name={photo.name}
          bind:adjusting cpu={device} bind:editing={photo.editing} disabled={home || openingPhoto || photo.running || exporting}>
          {#snippet replaceControl()}
            <input hidden type="file" accept="image/jpeg,image/png,image/webp" bind:this={replacement}
              onchange={event => {
                const file = event.currentTarget.files?.[0];
                event.currentTarget.value = '';
                if (!home && file) void openFile(file);
              }} />
            <Button variant="ghost" aria-keyshortcuts="Control+O" title="Replace image (Ctrl+O) · {retain ? 'Save new image to Library' : 'Open privately'}"
              disabled={busy || !photo || photo.running || photo.editing || adjusting || exporting || photo.reconciling}
              onclick={() => replacement?.click()}>Replace</Button>
          {/snippet}
        </PhotoViewport>
        <div class="editor-panel">
          {#if photo.result}
            <fieldset disabled={openingPhoto || photo.running || photo.editing || adjusting || photo.displayed !== photo.result} class="min-w-0 shrink-0 rounded-2xl border border-line bg-panel p-2 md:order-last">
              <Export photoId={photo.id} result={photo.result} bind:busy={exporting} />
            </fieldset>
          {/if}
          {#if previewFailed}
            <div role="alert" class="text-error">
              Couldn’t load the saved preview. Your edits are still in the project.
              <Button disabled={loadingPreview} onclick={() => photo && loadResult(photo.id)}>Retry preview</Button>
            </div>
          {:else}
            <Processing controls={viewport?.controls()} manageModels={() => preferences.manageModels()} {defaultEdge} refine={mode => viewport?.refine(mode)} {catalog} bind:recovery={photo.recovery} bind:model={() => model, chooseModel} metadata={photo.metadata} bind:cpu={device} photoId={photo.id} bind:result={photo.result} bind:running={photo.running} disabled={openingPhoto || photo.editing || photo.reconciling || exporting || adjusting} />
          {/if}
        </div>
      </main>
    </div>
  {/key}
{/if}

<footer class="bottom-0 z-20 flex min-h-12 flex-wrap items-center bg-stage px-3" class:sticky={!home}>
  <Models recovery={home ? undefined : photo?.recovery} {loadCatalog} bind:model={() => model, chooseModel} {device}
    onremoved={id => {
      if (id === 'matte' && defaultEdge === 'matte') defaultEdge = 'standard';
      if (id !== 'matte') preloadStatus = '';
    }}>
    {#snippet children(models)}
      <Preferences bind:this={preferences} bind:retain {busy} bind:device {models} {updates} {tour} />
    {/snippet}
  </Models>
  {#if !home && photo}
    <div class="flex min-w-0 flex-wrap items-center justify-center flex-1 gap-x-3 px-2 text-xs">
      {#if error}<span role="alert" class="text-error">{error}</span>{/if}
      <span class="truncate">{photo.name}</span>{@render saveState()}
      {#if !photo.saved}
        <button class="text-lavender underline underline-offset-2 disabled:opacity-50"
          disabled={busy || exporting || adjusting || photo.editing || photo.running || photo.reconciling}
          onclick={saveToLibrary}>Save to Library</button>
      {/if}
    </div>
  {/if}
  {#if home}
    <Storage refresh={refreshLibrary} />
    {#if !libraryOpen}
      <Button id="library" disabled={busy} variant="ghost" class="ml-auto" onclick={openLibrary}>Library{entries.length ? ' (' + entries.length + ')' : ''}</Button>
    {/if}
  {/if}
</footer>
