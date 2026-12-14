<script module lang="ts">
  export type UpdateService = {
    download?(version: string): Promise<string>;
    check(): Promise<{ status: 'current' | 'offline' } | { status: 'available'; version: string }>;
    // Only expose this when the platform persists opt-in, verifies packages
    // and applies them before a later launch. The editor cannot install.
    automatic?: {
      enabled: boolean;
      setEnabled(enabled: boolean): Promise<void>;
      prepareForNextLaunch(version: string): Promise<'deferred' | 'verificationFailed'>;
    };
  };
</script>

<script lang="ts">
  import { Button, DialogPrimitive as Dialog, Icon, Tabs } from '@weedout/ui';
  import Acceleration from './Acceleration.svelte';
  import { onMount, untrack, type Snippet } from 'svelte';

  let { device = $bindable(), retain = $bindable(), busy, models, updates, tour }: {
    tour?: Snippet<[boolean]>;
    updates?: UpdateService;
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
  let checking = $state(false);
  let automatic = $state(untrack(() => updates?.automatic?.enabled === true));
  let saving = $state(false);
  let preferenceError = $state('');
  async function changeAutomatic(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    input.checked = automatic;
    if (!updates?.automatic || checking || saving) return;
    saving = true;
    preferenceError = '';
    try {
      await updates.automatic.setEnabled(!automatic);
      automatic = !automatic;
    } catch {
      preferenceError = 'Could not save automatic updates. Try again.';
    } finally {
      saving = false;
    }
  }
  let startup = $state(localStorage.getItem('updates.startup') === 'true');
  let autoDownload = $state(localStorage.getItem('updates.download') === 'true');
  $effect(() => localStorage.setItem('updates.download', String(autoDownload)));
  let available = $state('');
  let downloading = $state(false);
  let message = $state('');
  function packageError(error: unknown) {
    if (error === 'missing') return 'No matching package for this copy. Check again later.';
    if (error === 'unsupported') return 'Unknown or incompatible package format. Reinstall or extract a fresh copy for this platform.';
    return '';
  }
  async function download() {
    if (!updates?.download || !available || downloading) return;
    downloading = true;
    message = 'Downloading and verifying…';
    try {
      const name = await updates.download(available);
      let next;
      if (name.endsWith('-setup.exe')) next = 'Run Weedout Setup from Downloads.';
      else if (name.endsWith('.deb')) next = `Open a terminal in Downloads and run sudo apt install ./${name}`;
      else if (name.endsWith('.zip')) next = 'Extract the entire ZIP into a fresh folder.';
      else if (name.endsWith('.tar.gz')) next = 'Extract the entire tar.gz archive into a fresh folder.';
      else throw 'unsupported';
      message = `Verified ${name} in Downloads. Save your work and close Weedout. ${next}`;
      available = '';
    } catch (error) {
      if (error === 'verification') message = 'Verification failed. Download discarded. Please retry later.';
      else if (error === 'read') message = 'Download interrupted. Check your connection and retry.';
      else if (error === 'exists') message = 'A different file with this name exists in Downloads. Move it and retry.';
      else if (error === 'changed') message = 'The latest release changed. Check again.';
      else message = packageError(error) || 'Download failed. Check your connection and Downloads folder, then retry.';
    } finally {
      downloading = false;
    }
  }
  $effect(() => localStorage.setItem('updates.startup', String(startup)));
  onMount(() => { if (startup) void check(); });
  let last = $state(localStorage.getItem('updates.last.' + __VERSION__) || 'Never');
  async function check() {
    if (!updates || checking || saving || downloading) return;
    available = '';
    message = '';
    checking = true;
    let shared = false;
    try {
      const result = await updates.check();
      shared = result.status === 'current' || result.status === 'offline';
      switch (result.status) {
        case 'current': last = 'Weedout is up to date.'; break;
        case 'offline': last = 'Offline. Reconnect and try again.'; break;
        case 'available': {
          last = `Weedout ${result.version} is available.`;
          if (updates.download) {
            available = result.version;
            if (autoDownload) await download();
          }
          if (automatic && updates.automatic) {
            try {
              const outcome = await updates.automatic.prepareForNextLaunch(result.version);
              last += outcome === 'deferred'
                ? ' Verified and prepared for the next launch.'
                : ' Verification failed. Update blocked.';
            } catch {
              last += ' Could not prepare the update. Try again.';
            }
          }
          break;
        }
        default: last = 'Check failed. Try again.';
      }
    } catch (error) {
      last = packageError(error) || (error === 'verification'
        ? 'Cannot verify the matching package. Check again later.'
        : 'Check failed. Try again.');
    } finally {
      checking = false;
    }
    // Other copies sharing this profile may have different packages available.
    if (shared) localStorage.setItem('updates.last.' + __VERSION__, last);
    else localStorage.removeItem('updates.last.' + __VERSION__);
  }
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
            {@render tour?.(true)}
            {#if tab === 'General'}<Acceleration />{/if}
          </div>
        </Tabs.Content>
        <Tabs.Content value="Models" class="overflow-auto p-1">{#if tab === 'Models'}{@render models()}{/if}</Tabs.Content>
        <Tabs.Content value="Updates" class="overflow-auto p-1">
          <div class="grid gap-4">
            <p class="font-semibold">Weedout {__VERSION__}</p>
            {#if !updates}
              <p class="text-muted">Update checks are unavailable in this build. No update service is configured.</p>
            {/if}
            <p role="status">Last check: {last}</p>
            <Button disabled={!updates || checking || saving || downloading} onclick={check}>{checking && !downloading ? 'Checking…' : 'Check now'}</Button>
            {#if message}<p role="status" class="break-words">{message}</p>{/if}
            {#if available}
              <Button disabled={downloading} onclick={download}>Download Weedout {available}</Button>
            {/if}
            <label><input type="checkbox" bind:checked={startup} disabled={!updates} /> Check for updates at startup</label>
            {#if updates?.download}
              <label><input type="checkbox" bind:checked={autoDownload} disabled={checking || downloading} /> Download updates automatically</label>
              <p class="text-muted">Checks use GitHub Releases. Weedout verifies the matching package and saves it to Downloads. You decide when to install it.</p>
            {:else}
            <div>
              <label><input type="checkbox" checked={automatic} onchange={changeAutomatic}
                disabled={!updates?.automatic || checking || saving} /> Install updates automatically</label>
              <p class="text-muted">{updates?.automatic
                ? 'After a check, download and verify updates for the next launch. Editing stays uninterrupted.'
                : 'Automatic installation is unavailable in this build.'}</p>
              {#if preferenceError}<p role="alert" class="text-error">{preferenceError}</p>{/if}
            </div>
            {/if}
          </div>
        </Tabs.Content>
      </Tabs.Root>
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
