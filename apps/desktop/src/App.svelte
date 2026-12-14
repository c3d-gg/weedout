<script lang="ts">
  import type { Cutout } from './stroke';
  import { replacePreview } from './preview';
  import { listen } from '@tauri-apps/api/event';
  import { invoke, isTauri } from '@tauri-apps/api/core';
  import { onMount, tick } from 'svelte';
  import { Button } from '@weedout/ui';
  import { PhotoViewport } from '../index';
  import Models, { openModels, type Entry as ModelEntry } from './Models.svelte';
  import Header from './Header.svelte';
  import Export from './Export.svelte';
  import Storage from './Storage.svelte';
  import Preferences from './Preferences.svelte';
  import ProcessingPanel from './ProcessingPanel.svelte';
  import Processing from './Processing.svelte';
  import Library, { type Entry } from './Library.svelte';
  import Comparison from './Comparison.svelte';

  let viewport = $state<ReturnType<typeof PhotoViewport>>();
  let defaultEdge = $state('clean');
  let preferences: ReturnType<typeof Preferences>;
  let model = $state(localStorage.getItem('processing.model') || 'lite');
  $effect(() => localStorage.setItem('processing.model', model));
  let device = $state(localStorage.getItem('processing.device') === 'cpu' ? 'cpu' : 'auto');
  let preloadStatus = $state('');
  $effect(() => localStorage.setItem('processing.device', device));
  let catalog = $state<ModelEntry[]>([]);
  let fallback = $state<ModelEntry>();
  function chooseModel(id: string) {
    model = id;
    fallback = undefined;
  }
  async function loadCatalog() {
    const entries = await invoke<ModelEntry[]>('model_catalog');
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

  let closePending = false;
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
    if (event.ctrlKey && (key === 'M' || (home ? key === 'O' : ['S', 'Z', 'Y'].includes(key)))) {
      event.preventDefault();
      if (!event.repeat) {
        if (key === 'M') return openModels();
        const trigger = document.querySelector<HTMLButtonElement>(`button[aria-keyshortcuts="Control+${key}"]`);
        trigger?.click();
      }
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
    const file = files[0];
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
      if (home && trigger instanceof HTMLElement &&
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
      <span role="status" class="shrink-0 text-muted">{status[0] === 'safe' ? 'Saved to Library' : status[1]}</span>
    {/if}
  {:else}<span class="shrink-0 text-muted">Private · in memory only</span>{/if}
{/snippet}

<Header manageModels={() => preferences.manageModels()} {home} disabled={exporting || adjusting || !!photo?.editing} goHome={() => navigate(true)} />
{#if closeBlocked && !busy}
  <p role="alert" class="text-center">Weedout stayed open while opening a photo. Try closing again.</p>
{/if}
<input hidden type="file" accept="image/jpeg,image/png,image/webp" bind:this={picker}
  onchange={() => { open(picker.files); picker.value = ''; }} />
{#if home && libraryOpen}
  <Library {entries} {busy} {replace} refresh={refreshLibrary} back={closeLibrary} remove={removeSaved}
    message={libraryError || error} select={() => picker.click()} {retain} />
{:else if home}
  <main class="mx-auto grid min-h-[calc(100dvh-88px)] max-w-6xl content-center items-center gap-8 px-5 py-8 md:grid-cols-[1fr_18rem] md:gap-8 md:px-12">
    <section class="mx-auto grid min-w-0 w-full max-w-md gap-5">
      <div>
        <p class="mb-2 font-mono text-xs tracking-widest text-accent">Local background removal</p>
        <h2 class="text-3xl font-semibold tracking-tight sm:text-4xl">Keep the subject.</h2>
      </div>
      {#if photo}
        <Button id="resume" disabled={busy} variant="ghost" class="min-w-0 justify-start border border-line bg-panel text-left" onclick={() => navigate(false)}>
          <img class="size-12 rounded object-contain" src={photo.url} alt="" />
          <span class="min-w-0"><span class="block text-ink">Resume edit</span><span class="block truncate font-normal">{photo.saved ? photo.name : 'Private photo'}</span></span>
        </Button>
      {/if}
      <label class="text-sm">
        <input type="checkbox" bind:checked={retain} disabled={busy} /> Save new photos and edits to Library
        <span class="mt-1 block text-muted">{retain ? 'Weedout keeps a local copy and saves completed edits automatically.' : 'Private mode keeps new photos only in memory. Choose Save PNG before leaving to keep a file.'}</span>
      </label>
      {#if photo}{@render saveState()}{/if}
      <div class={['drop-target rounded-2xl border border-dashed p-6 text-center', dragging ? 'border-accent bg-forest' : 'border-muted/60 bg-panel']}>
        <p class="mb-4 font-semibold">{dragging ? 'Release to open' : 'Drop a photo here'}</p>
        <div class="flex flex-wrap items-center justify-center gap-3">
          <Button aria-keyshortcuts="Control+O" title="Open photo (Ctrl+O)" class="px-6 py-3" disabled={busy} aria-busy={busy} onclick={() => picker.click()}>
            {busy ? 'Opening…' : 'Open photo'}
          </Button>
          <span class="text-sm text-muted">or paste <kbd class="rounded border border-line px-1.5 py-0.5 text-xs">Ctrl+V</kbd></span>
        </div>
        <p class="mt-4 text-xs text-muted">JPEG · PNG · WebP</p>
      </div>
      <div class="flex flex-wrap justify-center gap-1">
        <Storage refresh={refreshLibrary} />
        <Button id="library" disabled={busy} variant="ghost" onclick={openLibrary}>Library{entries.length ? ' (' + entries.length + ')' : ''}</Button>
      </div>
      {#if fallback}
        <p role="status" class="text-xs text-muted">Preferred model unavailable. New photos use {fallback.label}. Choose another in Models.</p>
      {/if}
      {#if preloadStatus}<p role="status" class="text-xs text-muted">{preloadStatus}</p>{/if}
      {#if error}<p role="alert" class="text-sm text-error">{error}</p>{/if}
    </section>
    <ProcessingPanel manageModels={() => preferences.manageModels()} edge={defaultEdge} setEdge={value => defaultEdge = value} {catalog} {model} choose={chooseModel} bind:cpu={device} disabled={busy} />
    {#if libraryError}
      <p role="alert" class="text-error">{libraryError} <button class="underline" onclick={refreshLibrary}>Retry</button></p>
    {:else if entries.length}
      <section aria-label="Recent imports" class="grid gap-2">
        {#each entries.slice(0, 5) as entry (entry.id)}
          <Button variant="ghost" disabled={busy} onclick={() => replace(entry)}>{entry.name}</Button>
        {/each}
        <Button id="view-library" variant="ghost" disabled={busy} onclick={openLibrary}>View library →</Button>
      </section>
    {:else}
      <Comparison />
    {/if}
  </main>
{/if}
{#if photo}
  {#key photo.url}
    <div hidden={home}>
      <main class="grid min-h-[calc(100dvh-88px)] grid-cols-1 grid-rows-[1fr_auto_auto] md:grid-cols-[minmax(0,1fr)_19rem] md:grid-rows-[1fr_auto] gap-1 p-2 sm:gap-4 sm:p-5">
        <PhotoViewport bind:this={viewport} bind:reconciling={photo.reconciling} bind:recovery={photo.recovery} bind:metadata={photo.metadata} photoId={photo.id} original={photo.url} bind:displayed={photo.displayed} bind:result={photo.result} name={photo.name}
          bind:adjusting cpu={device} bind:editing={photo.editing} disabled={home || photo.running || exporting} />
        <div class="flex min-w-0 flex-col items-center gap-2 md:max-h-[max(22rem,100dvh-164px)]">
          {#if previewFailed}
            <div role="alert" class="text-error">
              Couldn’t load the saved preview. Your edits are still in the project.
              <Button disabled={loadingPreview} onclick={() => photo && loadResult(photo.id)}>Retry preview</Button>
            </div>
          {:else}
            <Processing manageModels={() => preferences.manageModels()} {defaultEdge} refine={mode => viewport?.refine(mode)} {catalog} bind:recovery={photo.recovery} bind:model={() => model, chooseModel} metadata={photo.metadata} bind:cpu={device} photoId={photo.id} bind:result={photo.result} bind:running={photo.running} disabled={photo.editing || photo.reconciling || exporting || adjusting} />
          {/if}
          {#if photo.result}
            <fieldset disabled={photo.running || photo.editing || adjusting || photo.displayed !== photo.result} class="min-w-0 shrink-0">
              <Export photoId={photo.id} bind:busy={exporting} />
            </fieldset>
          {/if}
        </div>
        <p class="flex min-w-0 flex-wrap justify-center gap-3 text-sm md:col-span-2">
          <span class="truncate">{photo.name}</span>{@render saveState()}
        </p>
      </main>
    </div>
  {/key}
{/if}

<footer class="sticky bottom-0 z-20 flex h-12 items-center bg-stage px-3">
  <Models recovery={home ? undefined : photo?.recovery} {loadCatalog} bind:model={() => model, chooseModel} {device}>
    {#snippet children(models)}
      <Preferences bind:this={preferences} bind:retain {busy} bind:device {models} />
    {/snippet}
  </Models>
</footer>
