<script lang="ts">
  import { tick } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { Dialog, Button } from '@weedout/ui';

  let { refresh }: { refresh: () => Promise<void> } = $props();
  let path = $state<HTMLInputElement>();
  let current = $state('');
  let folder = $state('');
  let changing = $state(false);
  let error = $state('');
  let changed = $state(false);

  async function locate() {
    current = await invoke<string>('library_location');
  }

  function show(_node: HTMLElement) {
    if (changing) return;
    changed = false;
    error = current = folder = '';
    void locate().catch(reason => error = String(reason));
  }

  let picking = $state(false);
  async function browse() {
    if (picking || changing) return;
    picking = true;
    try {
      const selected = await invoke<string | null>('pick_library_folder');
      if (selected !== null) {
        folder = selected;
        changed = false;
        error = '';
      }
    } catch {
      error = 'Couldn’t open the folder picker. Type the full path or try again.';
    } finally { picking = false; }
  }

  async function choose(parent: string | null) {
    if (changing || picking) return;
    const trigger = document.activeElement;
    changing = true;
    changed = false;
    error = '';
    try {
      await invoke('choose_library', { parent });
      await Promise.all([refresh(), locate()]);
      folder = '';
      changed = true;
    } catch (reason) {
      error = typeof reason === 'string' ? reason : 'Couldn’t change Library. Check storage and try again.';
    } finally {
      changing = false;
      await tick();
      if (document.activeElement === trigger || document.activeElement === document.body) path?.focus();
    }
  }
</script>

<Dialog title="Library storage">
  {#snippet trigger()}Library storage{/snippet}
  <div class="mt-4 grid gap-4 text-sm" use:show>
    <div class="rounded-lg bg-stage p-3">
      <p class="mb-1 text-xs text-muted">Current Library</p>
      <p class="break-all font-mono text-xs">{current || (error ? 'Location unavailable' : 'Checking location…')}</p>
    </div>
    <p>Switch where you browse and save new photos. Existing projects and the current edit stay in their original Library.</p>
    <form class="grid gap-3" onsubmit={event => { event.preventDefault(); void choose(folder.trim()); }}>
      <div class="flex items-end gap-1">
        <label class="grid min-w-0 flex-1 gap-1">Parent folder
          <input class="min-w-0 rounded-lg border border-line bg-stage p-2" placeholder="Full path to an existing folder"
            required bind:this={path} bind:value={folder} disabled={changing || picking} />
        </label>
        <Button variant="ghost" disabled={changing} aria-busy={picking} onclick={browse}>Browse…</Button>
      </div>
      <p class="text-muted">Weedout creates or opens a “Weedout Library” subfolder here.</p>
      <div class="flex flex-wrap justify-between gap-2">
        <Button variant="ghost" disabled={changing || picking} onclick={() => choose(null)}>Use default</Button>
        <Button type="submit" disabled={changing || picking || !folder.trim()}>Use folder</Button>
      </div>
    </form>
    {#if error}<p role="alert" class="text-error">{error}</p>
    {:else if changing}<p role="status">Checking folder…</p>
    {:else if changed}<p role="status" class="text-accent">Library changed.</p>{/if}
  </div>
</Dialog>
