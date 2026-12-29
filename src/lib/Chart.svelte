<script lang="ts">
  import { areaPoints, HEIGHT, linePoints, SLOTS } from './chart';

  /** `kind` names the series' colour: a class below, and a variable in
   *  `src/app.css`. A class, since the CSP blocks style attributes. */
  export type Kind = 'cpu' | 'mem' | 'disk' | 'space' | 'read' | 'write' | 'gpu' | 'gpu-mem';
  export type Series = { label: string; kind: Kind; values: (number | null)[] };

  /** The first series is filled; the others are lines over it. */
  let { series, max }: { series: Series[]; max: number } = $props();
</script>

<svg
  viewBox="0 0 {SLOTS} {HEIGHT}"
  preserveAspectRatio="none"
  role="img"
  aria-label={series.map((s) => s.label).join(', ')}
>
  {#each [0.25, 0.5, 0.75] as f (f)}
    <line class="grid" x1="0" x2={SLOTS} y1={HEIGHT * f} y2={HEIGHT * f} />
  {/each}
  {#each series as s, i (s.label)}
    {#if i === 0}
      <polygon class={s.kind} points={areaPoints(s.values, max)} />
    {/if}
    <polyline class={s.kind} points={linePoints(s.values, max)} />
  {/each}
</svg>

<style>
  svg {
    display: block;
    width: 100%;
    height: 72px;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 0.3rem;
  }
  polygon {
    stroke: none;
    opacity: 0.18;
  }
  polyline {
    fill: none;
    stroke-width: 1.5;
    vector-effect: non-scaling-stroke;
    stroke-linejoin: round;
  }
  .grid {
    stroke: var(--border);
    stroke-width: 1;
    vector-effect: non-scaling-stroke;
  }
  .cpu {
    --c: var(--cpu);
  }
  .mem {
    --c: var(--mem);
  }
  .disk {
    --c: var(--disk);
  }
  .space {
    --c: var(--space);
  }
  .read {
    --c: var(--read);
  }
  .write {
    --c: var(--write);
  }
  .gpu {
    --c: var(--gpu);
  }
  .gpu-mem {
    --c: var(--gpu-mem);
  }
  polygon {
    fill: var(--c);
  }
  polyline {
    stroke: var(--c);
  }
</style>
