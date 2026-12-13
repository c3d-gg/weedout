<script lang="ts">
  import { invoke, isTauri } from '@tauri-apps/api/core';
  import references from './references.json';

  let { name }: { name: keyof typeof references } = $props();
  let failed = $state(false);
  async function open(event: MouseEvent) {
    if (!isTauri()) return;
    event.preventDefault();
    failed = false;
    try {
      await invoke('open_reference', { url: references[name] });
    } catch {
      failed = true;
    }
  }
</script>

<a class="underline" href={references[name]} target="_blank" rel="noopener noreferrer" onclick={open}>{name}</a>
{#if failed}<span class="break-all" role="alert">Open in your browser · {references[name]}</span>{/if}
