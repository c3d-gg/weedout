<script module lang="ts">
  export type Entry = { id: string; revision: number; name: string; favorite: boolean; tags: string[]; imported_us: number };
</script>

<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { Button } from '@weedout/ui';
  import { onMount, tick } from 'svelte';

  let { entries, busy, replace, refresh, back, message, select, retain, remove }: {
    remove: (id: string) => Promise<void>;
    back: () => void; message: string; select: () => void; retain: boolean;
    entries: Entry[]; busy: boolean; replace: (entry: Entry) => void; refresh: () => Promise<void>;
  } = $props();
  onMount(() => search?.focus());
  let query = $state('');
  let favorites = $state(false);
  let tag = $state('');
  let editing = $state('');
  let draft = $state('');
  let writing = $state(false);
  let error = $state('');
  let input = $state<HTMLInputElement>();
  let search = $state<HTMLInputElement>();
  let tagButton: HTMLButtonElement;

  function thumbnail(image: HTMLImageElement, id: string) {
    let url: string | undefined;
    const observer = new IntersectionObserver(([entry]) => {
      if (!entry.isIntersecting) return;
      observer.disconnect();
      invoke<ArrayBuffer>('library_thumbnail', { id }).then(png => {
        if (!image.isConnected) return;
        url = URL.createObjectURL(new Blob([png], { type: 'image/png' }));
        image.src = url;
      }).catch(() => image.alt = 'Preview unavailable');
    }, { rootMargin: '240px' });
    observer.observe(image);
    return { destroy() {
      observer.disconnect();
      if (url) URL.revokeObjectURL(url);
    }};
  }

  let confirmation: HTMLDialogElement;
  let removing = $state<Entry>();
  let removalError = $state('');

  async function confirmRemoval() {
    if (!removing || writing) return;
    writing = true;
    removalError = '';
    try {
      await remove(removing.id);
      if (!tags.includes(tag)) tag = '';
      if (!entries.length) {
        query = '';
        favorites = false;
      }
      confirmation.close();
      search?.focus();
    } catch (reason) {
      removalError = typeof reason === 'string' ? reason : 'Couldn’t remove the edit. Check storage and try again.';
    } finally {
      writing = false;
      await tick();
      if (confirmation.open) confirmation.querySelector('button')?.focus();
    }
  }

  async function cancelTags() {
    editing = error = '';
    await tick();
    tagButton.focus();
  }

  const tags = $derived([...new Set(entries.flatMap(e => e.tags))].sort());
  const visible = $derived(entries.filter(e =>
    (!favorites || e.favorite) && (!tag || e.tags.includes(tag)) &&
    e.name.toLowerCase().includes(query.trim().toLowerCase())));

  async function organize(entry: Entry, favorite: boolean, values: string[]) {
    if (writing) return;
    if (values.length > 32 || values.some(t => [...t].length > 48)) {
      error = 'Use up to 32 tags with at most 48 characters each.';
      return;
    }
    const trigger = editing ? tagButton : document.activeElement;
    writing = true;
    error = '';
    try {
      await invoke('organize_project', { id: entry.id, favorite, tags: values });
      editing = '';
      await refresh();
      if (!tags.includes(tag)) tag = '';
    } catch (reason) {
      error = typeof reason === 'string' ? reason : 'Couldn’t save changes. Try again.';
    } finally {
      writing = false;
      await tick();
      if (document.activeElement === document.body) {
        if (editing) input?.focus();
        else if (trigger instanceof HTMLElement && trigger.isConnected) trigger.focus();
        else search?.focus();
      }
    }
  }
</script>

<svelte:window onkeydown={event => {
  if (event.key === 'Escape' && !event.isComposing && !writing && event.target instanceof Element &&
      input?.form?.contains(event.target)) void cancelTags();
}} />

<main class="mx-auto max-w-7xl px-4 py-6 text-sm sm:px-8">
  <Button variant="ghost" disabled={busy || writing} id="back-home" onclick={back}>Back to Home</Button>
  <div class="my-4 flex flex-wrap items-center justify-between gap-3">
    <h1 class="text-3xl font-semibold tracking-tight">Library</h1>
    <Button aria-keyshortcuts="Control+O" disabled={busy || writing} onclick={select}>Select image</Button>
  </div>
  <p class="text-xs text-muted">{retain ? 'New images are saved to Library.' : 'New images stay private until saved.'}</p>
  {#if message}<p role="alert" class="my-3 text-error">{message} <button class="underline" onclick={refresh}>Refresh Library</button></p>{/if}
    <div class="my-5 grid grid-cols-2 items-center gap-3 sm:grid-cols-4">
      <input class="col-span-2 rounded-lg border border-line bg-stage px-3 py-2" type="search" bind:this={search} disabled={!!editing}
        aria-label="Search filenames" placeholder="Search filenames" bind:value={query} />
      <label><input type="checkbox" disabled={!!editing} bind:checked={favorites} /> Favorites only</label>
      <select class="min-w-0 rounded-lg border border-line bg-stage p-2" disabled={!!editing} aria-label="Filter by tag" bind:value={tag}>
        <option value="">All tags</option>
        {#each tags as value}<option>{value}</option>{/each}
      </select>
    </div>
  <div class="mb-4 flex items-center gap-4">
    <span role="status" class="text-muted">{visible.length} of {entries.length} saved</span>
    {#if query || favorites || tag}
      <button class="text-accent hover:underline" disabled={!!editing}
        onclick={() => { query = tag = ''; favorites = false; search?.focus(); }}>Clear filters</button>
    {/if}
  </div>
  <ul class="grid items-start gap-4 [grid-template-columns:repeat(auto-fill,minmax(min(100%,14rem),1fr))]">
    {#each visible as entry (entry.id)}
      <li class="min-w-0 rounded-2xl border border-line bg-panel p-2">
          <button class="block w-full rounded-xl p-1 text-left hover:bg-line" disabled={busy || writing || !!editing}
            aria-label={entry.name} title={entry.name} onclick={() => replace(entry)}>
            <img use:thumbnail={entry.id} class="mb-3 aspect-[4/3] w-full rounded-lg bg-stage object-contain" alt="" />
            <span class="block truncate font-semibold">{entry.name}</span>
            {#if entry.imported_us}
              <span class="text-xs text-muted">{new Date(entry.imported_us / 1000).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' })}</span>
            {/if}
          </button>
        <div class="flex items-center gap-1">
          <button class="rounded p-2 text-xl text-accent hover:bg-line" disabled={writing || !!editing}
            aria-label={(entry.favorite ? 'Unfavorite ' : 'Favorite ') + entry.name} aria-pressed={entry.favorite}
            onclick={() => organize(entry, !entry.favorite, entry.tags)}>{entry.favorite ? '★' : '☆'}</button>
          <button class="rounded p-2 text-muted hover:bg-line" aria-label={'Tags for ' + entry.name}
            disabled={writing || !!editing} onclick={async event => {
              tagButton = event.currentTarget;
              editing = entry.id; draft = entry.tags.join(', '); error = ''; await tick(); input?.focus();
            }}>Tags</button>
          <button class="ml-auto rounded p-2 text-muted hover:bg-line hover:text-error" disabled={busy || writing || !!editing}
            aria-label={'Remove ' + entry.name} onclick={async () => {
              removing = entry;
              removalError = '';
              await tick();
              confirmation.showModal();
            }}>Remove</button>
        </div>
        {#if editing === entry.id}
          <form class="grid gap-2 p-2" onsubmit={event => {
            event.preventDefault();
            void organize(entry, entry.favorite, draft.split(',').map(t => t.trim()).filter(Boolean));
          }}>
            <label class="grid gap-1">Comma-separated tags
              <input class="min-w-0 rounded border border-line bg-stage p-2" bind:this={input} bind:value={draft} disabled={writing} />
            </label>
            <div class="flex justify-end gap-2">
              <button type="button" disabled={writing} onclick={cancelTags}>Cancel</button>
              <Button type="submit" disabled={writing}>Save tags</Button>
            </div>
          </form>
        {:else}
          <div class="flex flex-wrap gap-1 px-2">
            {#each entry.tags as value}
              <button class="max-w-full truncate rounded-full bg-forest px-2 py-1 text-xs text-accent"
                disabled={!!editing} onclick={() => { tag = value; }}>{value}</button>
            {/each}
          </div>
        {/if}
      </li>
    {:else}
      <li class="col-span-full py-16 text-center text-muted">
        <span role="status">{entries.length ? 'No matching photos.' : 'No saved photos yet.'}</span>
      </li>
    {/each}
  </ul>
  {#if error}<p role="alert" class="text-error">{error}</p>{/if}
  <dialog bind:this={confirmation} aria-labelledby="remove-title" aria-describedby="remove-description"
    oncancel={event => { if (writing) event.preventDefault(); }}
    class="m-auto max-h-[calc(100dvh-2rem)] w-[min(26rem,100%-2rem)] overflow-auto rounded-2xl border border-line bg-panel p-5 text-ink backdrop:bg-black/60">
    <h2 id="remove-title" class="text-lg font-semibold">Remove from Library?</h2>
    <p id="remove-description" class="my-3 break-words">Remove the saved edit for <strong>{removing?.name}</strong>?
      Your original file stays on your computer. If this edit is open, it will stay in memory.</p>
    {#if removalError}<p role="alert" class="mb-3 text-error">{removalError}</p>{/if}
    <div class="flex flex-wrap justify-end gap-2">
      <Button variant="ghost" disabled={writing} onclick={() => confirmation.close()}>Cancel</Button>
      <Button disabled={writing} onclick={confirmRemoval}>{writing ? 'Removing…' : removalError ? 'Retry' : 'Remove'}</Button>
    </div>
  </dialog>
</main>
