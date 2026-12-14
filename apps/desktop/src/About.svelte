<script lang="ts">
  import { Button } from '@weedout/ui';

  const version = 'Weedout ' + __VERSION__;
  let status = $state<'idle' | 'busy' | 'error' | 'copied'>('idle');

  async function copyVersion() {
    status = 'busy';
    try {
      await navigator.clipboard.writeText(version);
      status = 'copied';
    } catch {
      status = 'error';
    }
  }
</script>

<p class="my-4 text-sm text-muted">Select, drop or paste a photo, then choose Remove background. Refine the mask with Erase and Restore. Save a PNG or copy the result. Your photos stay on this device.</p>
<div class="flex flex-wrap items-center justify-between gap-3 border-t border-line pt-4">
  <span class="font-mono text-sm select-all">{version}</span>
  <Button onclick={copyVersion} disabled={status === 'busy'} aria-busy={status === 'busy'}>
    {status === 'busy' ? 'Copying…' : 'Copy version'}
  </Button>
</div>
{#if status === 'error'}
  <p role="alert" class="mt-3 text-sm text-error">Clipboard unavailable. Select the version to copy it manually or try again.</p>
{:else if status === 'copied'}
  <p role="status" class="mt-3 text-sm text-accent">Version copied</p>
{/if}
