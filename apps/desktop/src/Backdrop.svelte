<script lang="ts">
  let { backdrop = $bindable('') }: { backdrop: string } = $props();
  const initial = '#D5FB82';
  let custom = $state(initial);
  let draft = $state(initial);
  let invalid = $state(false);
  const colors = $derived({ Checkerboard: '', White: 'white', Black: 'black', Custom: custom });

  function preview(value: string) {
    draft = value;
    invalid = !/^#?[0-9a-f]{6}$/i.test(value);
    if (invalid) return;
    custom = '#' + value.slice(-6);
    backdrop = custom;
  }
</script>

<div role="group" aria-label="Preview background" class="flex items-center gap-2 px-2">
  <span class="text-xs text-muted">Preview</span>
  {#each Object.entries(colors) as [name, color]}
    <button type="button" title={name} aria-label={name} aria-pressed={backdrop === color}
      class="size-6 rounded border border-muted aria-pressed:ring-2 aria-pressed:ring-accent"
      style:background={color || 'var(--checker) 0 0 / 12px 12px'}
      onclick={() => {
        draft = custom;
        invalid = false;
        backdrop = color;
      }}></button>
  {/each}
  <div class="grid w-20 text-xs">
    <input type="text" aria-label="Preview HEX" aria-invalid={invalid} aria-describedby="preview-format"
      class="w-full rounded border border-line bg-panel px-2 py-1 font-mono aria-invalid:border-error"
      spellcheck="false" value={draft} oninput={event => preview(event.currentTarget.value)}
      onkeydown={event => {
        if (event.ctrlKey && ['z', 'y'].includes(event.key.toLowerCase())) event.stopPropagation();
      }} />
    <span id="preview-format" class="text-center text-muted">
      {#if invalid}<span role="alert" class="text-error">6 hex digits</span>{:else}HEX{/if}
    </span>
  </div>
</div>
