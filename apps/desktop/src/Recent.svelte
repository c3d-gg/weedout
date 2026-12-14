<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import type { Entry } from './Library.svelte';
  import { replacePreview } from './preview';

  let { entry, busy, replace }: {
    entry: Entry; busy: boolean; replace: (entry: Entry) => void;
  } = $props();
  let url = $state('');
  const id = $derived(entry.id);
  const revision = $derived(entry.revision);

  $effect(() => {
    // A save changes the pixels. Fresh IPC objects and label edits do not.
    void revision;
    url = '';
    let disposed = false;
    let preview: string | undefined;
    invoke<ArrayBuffer>('library_thumbnail', { id }).then(bytes => {
      if (!disposed) url = preview = replacePreview(undefined, bytes);
    }).catch(() => {
      // The saved project may still open even when its thumbnail is unavailable.
    });
    return () => {
      disposed = true;
      if (preview) URL.revokeObjectURL(preview);
    };
  });
</script>

<button type="button" aria-label={entry.name} disabled={busy} onclick={() => replace(entry)}>
  <span class="tile">
    {#if url}
      <img src={url} alt="" class="size-full object-cover" onerror={() => url = ''} />
    {:else}
      <span class="block truncate p-1">{entry.name}</span>
    {/if}
  </span>
  <span class="caption">{entry.name}</span>
</button>

<style>
  button {
    width: 68px;
    margin-right: -20px;
    border-radius: 12px;
    cursor: pointer;
  }
  button:last-child { margin-right: 0; }
  .tile {
    display: grid;
    align-items: center;
    aspect-ratio: 1;
    overflow: hidden;
    background: var(--color-panel);
    border: 3px solid var(--color-stage);
    border-radius: inherit;
    transform: rotate(-6deg);
  }
  .caption {
    display: none;
    position: absolute;
    inset: 100% 0 auto;
    padding: 3px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    color: var(--color-lavender);
  }
  button:is(:hover, :focus-visible) { z-index: 1; }
  button:is(:hover, :focus-visible) .tile { transform: translateY(-10px); }
  button:is(:hover, :focus-visible) .caption { display: block; }
  :global(.stack:has(button:hover)) button:not(:hover) .caption { display: none; }
  @media (prefers-reduced-motion: no-preference) {
    .tile { transition: transform 180ms var(--ease-touch); }
  }
  @media (max-width: 780px) {
    button { width: 56px; margin-right: -16px; }
  }
</style>
