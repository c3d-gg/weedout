<script lang="ts">
  import { Dialog } from 'bits-ui';
  import type { Snippet } from 'svelte';
  import Button from './Button.svelte';
  import Icon from './Icon.svelte';

  let { title, trigger, children, shortcut }: { title: string; shortcut?: string; trigger: Snippet; children: Snippet } = $props();
</script>

<Dialog.Root>
  <Dialog.Trigger>
    {#snippet child({ props })}
      <Button variant="ghost" aria-keyshortcuts={shortcut} title={shortcut ? title + " (" + shortcut.replace("Control", "Ctrl") + ")" : undefined} {...props}>{@render trigger()}</Button>
    {/snippet}
  </Dialog.Trigger>
  <Dialog.Portal>
    <Dialog.Overlay class="fixed inset-0 z-40 bg-black/60" />
    <Dialog.Content
      data-slot="dialog-content"
      class="fixed top-1/2 left-1/2 z-50 max-h-[calc(100dvh-2rem)] w-[min(24rem,100%-2rem)] -translate-1/2 overflow-auto rounded-2xl border border-line bg-panel p-6 text-ink shadow-2xl"
    >
      <div class="flex items-center justify-between gap-2">
        <Dialog.Title class="text-xl font-semibold tracking-tight">{title}</Dialog.Title>
        <Dialog.Close>
          {#snippet child({ props })}
            <Button variant="ghost" aria-label="Close" {...props}><Icon name="close" /></Button>
          {/snippet}
        </Dialog.Close>
      </div>
      {@render children()}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
