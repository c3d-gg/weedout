<script lang="ts">
  import { Button, DialogPrimitive as Dialog } from '@weedout/ui';
  import illustration from './landscape.svg?no-inline';

  import { tick } from 'svelte';
  import BatchSetup from './BatchSetup.svelte';
  import type { LoadCatalog } from './Models.svelte';
  import { offlineSetup } from './Acceleration.svelte';

  let { replay, retain, device, loadCatalog, onstart, model = $bindable() }: {
    onstart: () => void;
    replay: boolean;
    retain: boolean; device: string; loadCatalog: LoadCatalog; model: string;
  } = $props();
  let open = $state(false);
  let step = $state(1);
  let visited = $state(false);
  let heading = $state<HTMLElement | null>(null);

  async function show(next: number) {
    step = next;
    if (step === 2) visited = true;
    await tick();
    heading?.focus();
  }
</script>

<Dialog.Root bind:open onOpenChange={value => {
  if (value) {
    onstart();
    step = 1;
    visited = false;
  }
}}>
  <Dialog.Trigger>
    {#snippet child({ props })}
      {#if replay}
        <Button variant="ghost" class="border border-line" {...props}>Replay tour</Button>
      {:else}
        <Button variant="ghost" aria-label="Quick tour" title="Quick tour" data-quick-tour {...props}>
          <span class="max-sm:hidden">Quick tour</span>
          <span class="grid size-4 place-content-center rounded-full border text-xs sm:hidden">?</span>
        </Button>
      {/if}
    {/snippet}
  </Dialog.Trigger>
  <Dialog.Portal>
    <Dialog.Overlay class="fixed inset-0 z-50 bg-black/60" />
    <Dialog.Content data-slot="dialog-content"
      class="fixed top-1/2 left-1/2 z-50 max-h-[calc(100dvh-2rem)] w-[min(32rem,100%-2rem)] -translate-1/2 overflow-auto rounded-2xl border border-line bg-panel p-5 text-sm text-ink shadow-2xl">
      <div class="flex items-center justify-between">
        <span class="text-xs font-semibold text-lavender">Step {step} of 3</span>
        <Dialog.Close class="rounded-lg p-2 hover:bg-line">Skip tour</Dialog.Close>
      </div>
      <Dialog.Title bind:ref={heading} tabindex={-1} class="mb-3 text-xl font-semibold tracking-tight">
        {step === 1 ? 'Welcome to Weedout' : step === 2 ? 'Choose what to download' : 'Check your cutout'}
      </Dialog.Title>
      {#if step === 1}
        <img src={illustration} alt="" class="mx-auto my-4 h-28" />
        <p>Select, drop or paste a photo. Images are processed on this PC and never uploaded.</p>
        <p class="mt-2 text-muted">{retain
          ? 'Save imports is on. New photos and edits go to your local Library.'
          : 'Private imports stay in memory unless you save them to your Library.'}</p>
      {:else if step === 3}
        <p>Compare the cutout with the original. Use Erase to remove stray background and Restore to bring back missing details.</p>
        <p class="mt-2 text-muted">Export a transparent PNG or save your edit to the Library to pick up later.</p>
      {/if}
      {#if visited}
        <div hidden={step !== 2}>
          <BatchSetup tour bind:model {device} {loadCatalog} oncontinue={() => show(3)} />
        </div>
      {/if}
      <div class="mt-4 flex items-center justify-between">
        {#if step > 1}
          <Button variant="ghost" disabled={offlineSetup.running} onclick={() => show(step - 1)}>Back</Button>
        {/if}
        {#if step === 1}
          <Button class="ml-auto" onclick={() => show(2)}>Next</Button>
        {:else if step === 3}
          <Button onclick={() => open = false}>Get started</Button>
        {/if}
      </div>
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
