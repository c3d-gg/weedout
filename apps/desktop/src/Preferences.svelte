<script lang="ts">
  import { Button, DialogPrimitive as Dialog, Icon, Tabs } from '@weedout/ui';
  import Acceleration from './Acceleration.svelte';
  import type { Snippet } from 'svelte';

  let { device = $bindable(), retain = $bindable(), busy, models }: {
    device: string; retain: boolean; busy: boolean; models: Snippet;
  } = $props();
  let open = $state(false);
  let returnTo: Element | null;
  export function manageModels() {
    returnTo = document.activeElement;
    tab = 'Models';
    open = true;
  }

  function restoreFocus(event: Event) {
    if (returnTo instanceof HTMLElement && returnTo.isConnected) {
      event.preventDefault();
      returnTo.focus();
    }
    returnTo = null;
  }

  let tab = $state('General');
  let preload = $state(localStorage.getItem('processing.preload') === 'true');
  $effect(() => localStorage.setItem('processing.preload', String(preload)));
</script>

<Dialog.Root bind:open onOpenChange={value => { if (value) tab = 'General'; }}>
  <Dialog.Trigger>
    {#snippet child({ props })}
      <Button variant="ghost" aria-label="Settings" title="Settings" {...props}>
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
          <path d="M10 2h4l.6 2.6 2.5 1.5 2.6-.8 2 3.4-2 1.9v2.8l2 1.9-2 3.4-2.6-.8-2.5 1.5L14 22h-4l-.6-2.6-2.5-1.5-2.6.8-2-3.4 2-1.9v-2.8l-2-1.9 2-3.4 2.6.8 2.5-1.5Z"/>
          <circle cx="12" cy="12" r="3.5"/>
        </svg>
      </Button>
    {/snippet}
  </Dialog.Trigger>
  <Dialog.Portal>
    <Dialog.Overlay class="fixed inset-0 z-40 bg-black/60" />
    <Dialog.Content onCloseAutoFocus={restoreFocus} data-slot="dialog-content"
      class="fixed top-1/2 left-1/2 z-50 flex max-h-[calc(100dvh-2rem)] w-[min(32rem,100%-2rem)] -translate-1/2 flex-col rounded-2xl border border-line bg-panel p-4 text-sm shadow-2xl">
      <div class="flex items-center justify-between">
        <Dialog.Title class="text-xl font-semibold tracking-tight">Settings</Dialog.Title>
        <Dialog.Close aria-label="Close" class="rounded-lg p-2 hover:bg-line"><Icon name="close" /></Dialog.Close>
      </div>
      <Tabs.Root bind:value={tab} class="flex min-h-0 flex-col">
        <Tabs.List aria-label="Settings" class="my-3 grid grid-cols-3 rounded-xl bg-stage p-1">
          {#each ['General', 'Models', 'Updates'] as name}
            <Tabs.Trigger value={name} class="rounded-lg py-2 font-semibold text-muted hover:text-ink aria-selected:bg-line aria-selected:text-accent">{name}</Tabs.Trigger>
          {/each}
        </Tabs.List>
        <Tabs.Content value="General" class="overflow-auto p-1">
          <div class="grid gap-4">
            <label>
              <input type="checkbox" bind:checked={retain} disabled={busy} /> Save imports to Library
              <span class="block text-muted">Save new photos and edits on this device, or leave off to keep them in memory.</span>
            </label>
            <label class="grid gap-1">Processing device
              <select class="rounded border border-line bg-panel p-2" bind:value={device}>
                <option value="auto">Automatic</option>
                <option value="cpu">CPU only</option>
              </select>
            </label>
            <p class="text-muted">Automatic tries CUDA first and falls back to CPU. CPU only skips CUDA.</p>
            <label><input type="checkbox" bind:checked={preload} /> Preload model at startup
              <span class="block text-muted">Uses more memory to speed up the first cutout.</span>
            </label>
            {#if tab === 'General'}<Acceleration />{/if}
          </div>
        </Tabs.Content>
        <Tabs.Content value="Models" class="overflow-auto p-1">{#if tab === 'Models'}{@render models()}{/if}</Tabs.Content>
        <Tabs.Content value="Updates" class="overflow-auto p-1">
          <p class="font-semibold">Weedout {__VERSION__}</p>
          <p class="mt-1 text-muted">Update checks are unavailable in this build.</p>
        </Tabs.Content>
      </Tabs.Root>
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
