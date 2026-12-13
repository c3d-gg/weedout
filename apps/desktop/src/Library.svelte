<script module lang="ts">
  export type Entry = { id: string; name: string; favorite: boolean; tags: string[]; imported_us: number };
</script>

<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { Button } from '@weedout/ui';
  import { tick } from 'svelte';

  let { entries, busy, replace, refresh }: {
    entries: Entry[]; busy: boolean; replace: (entry: Entry) => void; refresh: () => Promise<void>;
  } = $props();
  let expanded = $state(false);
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

  async function cancelTags() {
    editing = error = '';
    await tick();
    tagButton.focus();
  }

  const tags = $derived([...new Set(entries.flatMap(e => e.tags))].sort());
  const visible = $derived(expanded ? entries.filter(e =>
    (!favorites || e.favorite) && (!tag || e.tags.includes(tag)) &&
    e.name.toLowerCase().includes(query.trim().toLowerCase())) : entries.slice(0, 3));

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

<section class="min-w-0 rounded-2xl border border-line bg-panel p-4 text-sm" aria-label="Saved photos">
  <div class="flex items-center justify-between gap-2">
    <h2 class="text-lg font-semibold">{expanded ? 'Library' : 'Recent imports'}</h2>
    <Button variant="ghost" disabled={!!editing} aria-expanded={expanded} onclick={() => expanded = !expanded}>
      {expanded ? 'Show recent' : 'Library (' + entries.length + ')'}
    </Button>
  </div>
  {#if expanded}
    <div class="my-3 grid grid-cols-2 items-center gap-3">
      <input class="col-span-2 rounded-lg border border-line bg-stage px-3 py-2" type="search" bind:this={search} disabled={!!editing}
        aria-label="Search filenames" placeholder="Search filenames" bind:value={query} />
      <label><input type="checkbox" disabled={!!editing} bind:checked={favorites} /> Favorites only</label>
      <select class="min-w-0 rounded-lg border border-line bg-stage p-2" disabled={!!editing} aria-label="Filter by tag" bind:value={tag}>
        <option value="">All tags</option>
        {#each tags as value}<option>{value}</option>{/each}
      </select>
    </div>
  {/if}
  <ul class="max-h-[50dvh] overflow-y-auto p-1.5">
    {#each visible as entry (entry.id)}
      <li class="border-t border-line py-2">
        <div class="flex items-center gap-1">
          <button class="min-w-0 flex-1 rounded p-2 text-left hover:bg-line" disabled={busy || writing || !!editing}
            aria-label={entry.name} title={entry.name} onclick={() => replace(entry)}>
            <span class="block truncate font-semibold">{entry.name}</span>
            {#if entry.imported_us}
              <span class="text-xs text-muted">{new Date(entry.imported_us / 1000).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' })}</span>
            {/if}
          </button>
          <button class="rounded p-2 text-xl text-accent hover:bg-line" disabled={writing || !!editing}
            aria-label={(entry.favorite ? 'Unfavorite ' : 'Favorite ') + entry.name} aria-pressed={entry.favorite}
            onclick={() => organize(entry, !entry.favorite, entry.tags)}>{entry.favorite ? '★' : '☆'}</button>
          <button class="rounded p-2 text-muted hover:bg-line" aria-label={'Tags for ' + entry.name}
            disabled={writing || !!editing} onclick={async event => {
              tagButton = event.currentTarget;
              editing = entry.id; draft = entry.tags.join(', '); error = ''; await tick(); input?.focus();
            }}>Tags</button>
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
                disabled={!!editing} onclick={() => { expanded = true; tag = value; }}>{value}</button>
            {/each}
          </div>
        {/if}
      </li>
    {:else}
      <li class="py-6 text-center text-muted"><span role="status">No matching photos.</span>
        <button class="underline" onclick={() => { query = tag = ''; favorites = false; search?.focus(); }}>Clear filters</button>
      </li>
    {/each}
  </ul>
  {#if error}<p role="alert" class="text-error">{error}</p>{/if}
</section>
