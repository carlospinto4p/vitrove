<script lang="ts">
  import type { Kind } from './Chart.svelte';
  import { PIE_R, pieDash } from './chart';
  import { pct } from './format';

  /** A ring filled to `share` (0 to 1), with the percent in its middle and
   *  an optional `caption` under it. */
  let {
    share,
    kind,
    label,
    caption = '',
  }: { share: number; kind: Kind; label: string; caption?: string } = $props();
</script>

<figure>
  <svg viewBox="0 0 36 36" role="img" aria-label="{label} {pct(share * 100)}">
    <circle class="track" cx="18" cy="18" r={PIE_R} />
    <!-- The arc starts at the top and runs clockwise. -->
    <circle
      class="arc {kind}"
      cx="18"
      cy="18"
      r={PIE_R}
      stroke-dasharray={pieDash(share)}
      transform="rotate(-90 18 18)"
    />
    <text x="18" y="18" class="num">{pct(share * 100)}</text>
  </svg>
  {#if caption}<figcaption class="muted">{caption}</figcaption>{/if}
</figure>

<style>
  figure {
    margin: 0;
    display: grid;
    justify-items: center;
    gap: 0.1rem;
  }
  svg {
    display: block;
    width: 3rem;
    height: 3rem;
  }
  circle {
    fill: none;
    stroke-width: 4;
  }
  .track {
    stroke: var(--border);
  }
  text {
    fill: var(--text);
    font-size: 8.5px;
    text-anchor: middle;
    dominant-baseline: central;
  }
  figcaption {
    font-size: 0.7rem;
    line-height: 1;
    white-space: nowrap;
  }
  .cpu {
    stroke: var(--cpu);
  }
  .mem {
    stroke: var(--mem);
  }
  .disk {
    stroke: var(--disk);
  }
  .space {
    stroke: var(--space);
  }
  .gpu {
    stroke: var(--gpu);
  }
  .gpu-mem {
    stroke: var(--gpu-mem);
  }
</style>
