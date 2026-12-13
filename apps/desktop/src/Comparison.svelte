<script lang="ts">
  let split = $state(39);
</script>

<figure class="mx-auto w-full max-w-xl">
  <div class="print relative isolate aspect-[2/1] overflow-hidden rounded-2xl shadow-2xl" style:--split={split + '%'}>
    <svg class="absolute inset-0 size-full" aria-hidden="true">
      <defs>
        <pattern id="checks" patternUnits="userSpaceOnUse" width="24" height="24">
          <rect width="24" height="24" fill="var(--color-line)" />
          <path d="M12 0h12v12H12zM0 12h12v12H0z" fill="var(--color-panel)" />
        </pattern>
      </defs>
      <rect width="100%" height="100%" fill="url(#checks)" />
    </svg>
    <svg class="relative" viewBox="0 0 600 300" role="img" aria-label="Illustration of a toucan against a sunset">
      <defs>
        <linearGradient id="sky" x2="0" y2="1">
          <stop stop-color="#e77351"/><stop offset="1" stop-color="#ffd48c"/>
        </linearGradient>
        <linearGradient id="bill" x2="0.8" y2="0.5">
          <stop stop-color="#ffcf41"/><stop offset=".65" stop-color="#ff862b"/><stop offset="1" stop-color="#ee4925"/>
        </linearGradient>
        <linearGradient id="feather" x2=".9" y2=".5">
          <stop stop-color="#28746c"/><stop offset=".7" stop-color="#103438"/><stop offset="1" stop-color="#10262a"/>
        </linearGradient>
      </defs>
      <g style:clip-path={'inset(0 ' + (100 - split) + '% 0 0)'}>
        <path fill="url(#sky)" d="M0 0h600v300H0z"/>
        <circle cx="151" cy="117" r="82" fill="#ffe298"/>
        <path fill="#ac5041" d="M0 113Q83 182 226 168T600 112V300H0Z"/>
        <path fill="#6b403b" d="M0 242Q110 178 249 207T600 153V300H0Z"/>
        <path fill="#303a31" d="M0 300V160Q47 192 57 262Q58 186 95 158Q97 218 75 266Q105 220 166 222L97 300ZM600 300V110Q541 153 545 249Q530 179 478 170L526 300Z"/>
      </g>
      <path fill="url(#feather)" d="M100 300Q127 252 175 214Q212 180 226 116C239 44 299 30 348 58L362 150Q386 224 319 300Z"/>
      <path fill="#091f24" d="M128 300Q214 161 270 230Q291 255 258 300Z"/>
      <path fill="#fff1c3" d="M354 71Q277 55 273 126C268 193 330 176 324 243Q379 211 359 140Z"/>
      <path fill="url(#bill)" d="M344 56Q527 36 507 163Q493 140 454 142L348 154Q333 102 344 56Z"/>
      <path fill="#172c2e" d="M480 86Q516 108 507 163Q498 146 472 143Q490 120 480 86Z"/>
      <path fill="#af3a25" d="M346 130Q437 127 479 135L346 136Z"/>
      <ellipse cx="307" cy="111" rx="26" ry="24" fill="#76bc96"/>
      <circle cx="307" cy="111" r="15" fill="#0a2023"/>
      <circle cx="312" cy="106" r="4" fill="white"/>
    </svg>
    <div class="divider absolute inset-y-0" aria-hidden="true"></div>
    <span class="grip" aria-hidden="true">‹ ›</span>
    <input class="absolute inset-0 size-full cursor-ew-resize opacity-0" type="range"
      aria-label="Original background" min="0" max="100" bind:value={split} />
  </div>
  <figcaption class="mt-4 flex flex-wrap justify-between gap-1 font-mono text-xs text-muted">
    <span>Original</span><span>Drag to compare</span><span>Cutout</span>
  </figcaption>
</figure>

<style>
  .print:has(:focus-visible) { outline: 2px solid var(--color-accent); outline-offset: 4px; }
  .divider {
    left: var(--split);
    display: grid;
    place-content: center;
    width: 2px;
    background: var(--color-ink);
  }
  .grip {
    left: clamp(1.125rem, var(--split), 100% - 1.125rem);
    display: grid;
    place-content: center;
    position: absolute;
    top: 50%;
    transform: translate(-50%, -50%);
    width: 2.25rem;
    aspect-ratio: 1;
    border-radius: 50%;
    background: var(--color-ink);
    color: var(--color-stage);
    font-weight: bold;
    box-shadow: 0 2px 8px #0005;
  }
  .print:is(:hover, :focus-within) span { background: var(--color-accent); }
</style>
