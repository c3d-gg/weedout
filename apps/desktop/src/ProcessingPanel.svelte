<script lang="ts">
  import { accelerationBusy, offlineSetup } from './Acceleration.svelte';
  import { modes } from './Edges.svelte';
  import type { Snippet } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { checkModel } from './modelStatus';
  import type { Entry } from './Models.svelte';

  let { home = false, manageModels, edge, setEdge, edgesLocked = false, catalog, model, choose, cpu = $bindable(), disabled, running = false, children }:
    { home?: boolean; manageModels: () => void; edge: string; setEdge: (mode: string) => void; edgesLocked?: boolean; catalog: Entry[]; model: string; choose: (id: string) => void; cpu: string; disabled: boolean; running?: boolean; children?: Snippet } = $props();

  const names: Record<string, [string, string]> = {
    general: ['General', 'Objects, pets and scenes.'],
    portrait: ['Portrait', 'People and hair.'],
    lite: ['Light', 'General Lite for lower memory use.'],
  };
  const segmenters = $derived(catalog.filter(item => !item.refinement));
  const selected = $derived(segmenters.find(item => item.id === model));
  const readiness: Record<string, string> = {
    Install: 'NVIDIA acceleration needs a download.',
    Repair: 'NVIDIA acceleration needs repair.',
    Verify: 'NVIDIA files verified. GPU use is checked at runtime.',
    Unavailable: 'GPU unavailable. Processing uses CPU.',
  };
  let gpu = $state('');
  const matte = $derived(edge === 'matte' ? catalog.find(item => item.id === 'matte') : undefined);
  const status = $derived(selected?.info?.[2]);
  $effect(() => {
    if (!catalog.length || cpu === 'cpu') { gpu = ''; return; }
    if (offlineSetup.running || accelerationBusy()) { gpu = 'Setup in progress.'; return; }
    let current = true;
    invoke<[string, number]>('nvidia_status')
      .then(([action]) => { if (current) gpu = readiness[action]; })
      .catch(() => { if (current) gpu = 'GPU readiness unknown.'; });
    return () => { current = false; };
  });
  $effect(() => {
    if (selected) void checkModel(selected);
    if (matte) void checkModel(matte);
  });
</script>

<aside aria-label="Processing" class="processing">
  <div class="flex flex-wrap items-center justify-between gap-2">
    <h2 class="text-base font-semibold">Processing</h2>
    <button class="cursor-pointer text-xs text-accent hover:underline" onclick={manageModels}>Manage models</button>
  </div>
  <div>
    <label>Device
      <select aria-label={home ? 'Preferred device' : 'Processing device'} disabled={running} bind:value={cpu}>
        <option value="auto">GPU</option>
        <option value="cpu">CPU only</option>
      </select>
    </label>
    <p>{cpu === 'cpu' ? 'Skip GPU for the next run.' : 'Automatic CPU fallback.'} {gpu}</p>
  </div>
  <div>
    <label>Model
      <select aria-label="Next model" value={model} disabled={disabled || !selected}
        onchange={event => {
          const value = event.currentTarget.value;
          event.currentTarget.value = model;
          choose(value);
        }}>
        {#each segmenters as item (item.id)}
          <option value={item.id}>{names[item.id]?.[0] ?? item.label}</option>
        {:else}
          <option value={model}>Catalog unavailable</option>
        {/each}
      </select>
    </label>
    <p>{names[model]?.[1] ?? selected?.purpose}</p>
    {#if status === 'missing'}
      <p>Download {names[model]?.[0] ?? selected?.label} in Manage models.</p>
    {:else if status && status !== 'verified'}
      <p>{status === 'invalid' ? 'Repair this model' : 'Check this model'} in Manage models.</p>
    {/if}
  </div>
  <div>
    <h3 class="mb-1 font-semibold">Edges</h3>
    <div role="group" aria-label="Edges" class="choices">
      {#each modes as [id, name, description]}
        <button aria-pressed={edge === id} title={description}
          disabled={edgesLocked || running || disabled || edge === id} onclick={() => setEdge(id)}>{name}</button>
      {/each}
    </div>
    <p>{modes.find(([id]) => id === edge)?.[2]}</p>
    {#if matte?.info?.[2] === 'missing'}
      <p>Download ViTMatte in Manage models.</p>
    {:else if matte?.info && matte.info[2] !== 'verified'}
      <p>Check ViTMatte in Manage models.</p>
    {/if}
  </div>
  {@render children?.()}
</aside>

<style>
  .processing {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 14px;
    width: min(100%, 19rem);
    align-self: start;
    flex: 0 1 auto;
    justify-self: center;
    padding: 16px;
    background: #191a1d;
    border: 1px solid #343538;
    border-radius: 16px;
    box-shadow: 0 12px 38px #0003;
    font-size: 13px;
    overflow-wrap: anywhere;
    scrollbar-width: thin;
    scrollbar-color: #57595f transparent;
  }
  @media (min-width: 768px) {
    .processing { max-height: calc(100dvh - 6rem); overflow: auto; }
  }
  .choices { display: grid; grid-template-columns: 1fr 1fr; padding: 3px; gap: 3px; background: #101113; border-radius: 10px; }
  .choices button { border-radius: 7px; padding: 6px 2px; color: var(--color-muted); }
  .choices button[aria-pressed=true] { background: #343339; color: #d3c7ff; font-weight: 600; }
  .choices button:enabled:hover { background: #292a30; color: white; cursor: pointer; }
  @media (prefers-reduced-motion: no-preference) {
    .choices button { transition: background-color 140ms, color 140ms; }
  }
  label { display: grid; gap: 5px; font-weight: 600; }
  select {
    width: 100%;
    border: 1px solid #38393e;
    border-radius: 9px;
    background: #101113;
    padding: 8px;
  }
  p { margin-top: 5px; color: var(--color-muted); font-size: 12px; }
  @media (min-width: 768px) and (max-height: 760px) {
    .processing { gap: 8px; padding: 12px; }
    label { grid-template-columns: 4rem 1fr; align-items: center; }
    select { padding-block: 5px; }
    .choices button { padding-block: 4px; }
  }
</style>
