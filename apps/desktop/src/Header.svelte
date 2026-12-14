<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke, isTauri } from '@tauri-apps/api/core';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { Button, Dialog, Icon } from '@weedout/ui';
  import About from './About.svelte';
  import logo from './weedout.svg?no-inline';

  let { manageModels, home, disabled, goHome, tour, readiness }: {
    readiness: string;
    manageModels: () => void; home: boolean; disabled: boolean; goHome: () => void; tour: import('svelte').Snippet;
  } = $props();
  let caption = $state<ReturnType<typeof getCurrentWindow>>();
  let maximized = $state(false);
  let label = $derived(maximized ? 'Restore' : 'Maximize');
  let compactLabel = $derived(home && caption ? 'max-[720px]:sr-only' : 'max-sm:sr-only');
  let request = 0;

  async function sync() {
    if (!caption) return;
    const id = ++request;
    const value = await caption.isMaximized();
    if (id === request) maximized = value;
  }

  onMount(() => {
    if (!isTauri()) return;
    const listener = invoke<boolean>('plugin:window|is_decorated').then(async decorated => {
      if (decorated === false) {
        caption = getCurrentWindow();
        // A native maximize can leave the CSS viewport dimensions unchanged.
        const unlisten = await caption.onResized(sync).catch(() => {
          window.addEventListener('resize', sync);
          return () => window.removeEventListener('resize', sync);
        });
        void sync();
        return unlisten;
      }
    }).catch(() => {});
    return () => { void listener.then(unlisten => unlisten?.()); };
  });
</script>

<header data-tauri-drag-region={caption ? '' : undefined}
  class="sticky top-0 z-30 flex h-10 select-none items-center gap-[7px] border-b border-white/5 bg-stage pl-[15px]">
  {#if home}
    <div class="pointer-events-none flex items-center gap-[7px] text-[15px] font-semibold tracking-tight">
      <img src={logo} alt="" class="size-[24px]" /> <span class="max-[420px]:sr-only">Weedout</span>
    </div>
  {:else}
    <Button id="home" aria-keyshortcuts="Escape" title="Home (Esc)" {disabled} variant="ghost" onclick={goHome}>← Home</Button>
  {/if}
  <div class="ml-auto flex items-center gap-1">
    {#if home}
      <span class="mr-2 flex items-center gap-2 text-xs text-muted max-sm:sr-only">
        <span class="size-1.5 rounded-full {readiness === 'Ready to import' ? 'bg-accent' : 'bg-current'}"></span>{readiness}
      </span>
    {/if}
    <Dialog title="About Weedout">
      {#snippet trigger()}<Icon name="info" /><span class={compactLabel}>Help</span>{/snippet}
      <About />
    </Dialog>
    <Button variant="ghost" aria-keyshortcuts="Control+M" aria-label="Manage models" title="Manage models (Ctrl+M)" onclick={manageModels}>
      <span><span class={compactLabel}>Manage</span> models</span>
    </Button>
    {#if home}{@render tour()}{/if}
  </div>
  {#if caption}
    <div class="caption">
      <button type="button" aria-label="Minimize" title="Minimize" onclick={() => caption?.minimize()}>
        <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M1 6.5h10"/></svg>
      </button>
      <button type="button" aria-label={label} title={label} onclick={async () => { await caption?.toggleMaximize(); await sync(); }}>
        <svg viewBox="0 0 12 12" aria-hidden="true">
          <path d={maximized ? 'M1.5 3.5h7v7h-7z M3.5 3.5v-2h7v7h-2' : 'M1.5 1.5h9v9h-9z'}/>
        </svg>
      </button>
      <button type="button" class="close" aria-label="Close" title="Close" onclick={() => caption?.close()}>
        <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M1 1l10 10M11 1L1 11"/></svg>
      </button>
    </div>
  {/if}
</header>

<style>
  header :global(.control) { padding-block: 5px; }
  .caption { display: flex; align-self: stretch; margin-left: 8px; }
  button { width: 46px; display: grid; place-items: center; cursor: default; }
  button:hover { background: var(--color-line); }
  .close:hover { background: #c42b1c; color: white; }
  button:focus-visible { outline-offset: -3px; }
  svg { width: 12px; fill: none; stroke: currentColor; }
  @media (max-width: 760px) {
    .caption { margin-left: 0; }
    button { width: 36px; }
  }
  @media (max-width: 420px) {
    header { padding-left: 6px; gap: 2px; }
    header :global(.control) { padding-inline: 4px; }
  }
</style>
