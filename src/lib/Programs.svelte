<script lang="ts">
  import type { Kind } from './Chart.svelte';

  /** One row: `share` (0 to 1) sets the bar's length. */
  export type Row = { name: string; procs: number; share: number; text: string };

  let { rows, kind, empty }: { rows: Row[]; kind: Kind; empty: string } = $props();
</script>

{#if rows.length === 0}
  <p class="muted none">{empty}</p>
{:else}
  <ul>
    {#each rows as r (r.name)}
      <li>
        <span class="name" title={r.name}>
          {r.name}{#if r.procs > 1}<span class="muted"> ×{r.procs}</span>{/if}
        </span>
        <!-- An SVG bar: its length cannot be a style attribute under the CSP. -->
        <svg viewBox="0 0 100 1" preserveAspectRatio="none" aria-hidden="true">
          <rect class={kind} width={Math.min(Math.max(r.share, 0), 1) * 100} height="1" />
        </svg>
        <span class="num">{r.text}</span>
      </li>
    {/each}
  </ul>
{/if}

<style>
  ul {
    list-style: none;
    margin: 0.4rem 0 0;
    padding: 0;
    display: grid;
    gap: 0.2rem;
  }
  li {
    display: grid;
    /* A fixed number column, so the bars of a list start and end together.
       It holds the GPU's `100% · 1023 MiB`. */
    grid-template-columns: 9rem 1fr 8.5rem;
    align-items: center;
    gap: 0.5rem;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .num {
    text-align: right;
  }
  svg {
    width: 100%;
    height: 0.5rem;
    background: var(--border);
    border-radius: 0.15rem;
  }
  .none {
    margin: 0.4rem 0 0;
  }
  .cpu {
    fill: var(--cpu);
  }
  .mem {
    fill: var(--mem);
  }
  .read {
    fill: var(--read);
  }
  .write {
    fill: var(--write);
  }
  .gpu {
    fill: var(--gpu);
  }
  .gpu-mem {
    fill: var(--gpu-mem);
  }
</style>
