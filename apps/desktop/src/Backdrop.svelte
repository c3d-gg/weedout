<script lang="ts">
  let { backdrop = $bindable('') }: { backdrop: string } = $props();
  const formatId = $props.id();
  const initial = '#7C6EE6';
  let custom = $state(initial);
  let draft = $state(initial);
  let invalid = $state(false);
  const colors = $derived({ Checkerboard: '', White: 'white', Black: 'black', Custom: custom });

  function preview(value: string) {
    draft = value;
    const clean = value.trim();
    invalid = !/^#?[0-9a-f]{6}$/i.test(clean);
    if (invalid) return;
    custom = '#' + clean.slice(-6);
    backdrop = custom;
  }
</script>

<div role="group" aria-label="Preview background" class="flex flex-wrap items-center gap-2">
  <span class="w-full font-semibold">Preview background</span>
  {#each Object.entries(colors) as [name, color]}
    <button type="button" title={name} aria-label={name} aria-pressed={backdrop === color}
      class="size-6 rounded border border-muted focus-visible:outline-offset-4 aria-pressed:border-stage aria-pressed:ring-2 aria-pressed:ring-accent"
      style:background={color || 'var(--checker) 0 0 / 12px 12px'}
      onclick={() => {
        draft = custom;
        invalid = false;
        backdrop = color;
      }}></button>
  {/each}
  <div class="grid w-24 text-xs">
    <input type="text" aria-label="Preview HEX" aria-invalid={invalid} aria-describedby={formatId}
      class="w-full rounded border border-line bg-panel px-2 py-1 font-mono aria-invalid:border-error"
      spellcheck="false" value={draft} oninput={event => preview(event.currentTarget.value)}
      onkeydown={event => {
        if (event.key === 'Escape' && !event.isComposing && draft !== custom) {
          event.stopPropagation();
          draft = custom;
          invalid = false;
        }
        if (event.ctrlKey && ['z', 'y'].includes(event.key.toLowerCase())) event.stopPropagation();
      }} />
    <span id={formatId} class="text-center whitespace-nowrap text-muted">
      {#if invalid}<span role="alert" class="text-error">Use #RRGGBB</span>{:else}#RRGGBB{/if}
    </span>
  </div>
</div>
