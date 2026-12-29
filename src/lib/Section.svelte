<script lang="ts">
  import type { Snippet } from 'svelte';

  /** One row of the popup: its pies, title and summary, and a click opens
   *  it to show `children` (the chart and the programs). Closed at first,
   *  so the popup stays small. A section with no `children` does not open. */
  let {
    title,
    summary,
    pies,
    children,
  }: { title: string; summary: string; pies?: Snippet; children?: Snippet } = $props();

  let open = $state(false);
</script>

<section>
  <button
    type="button"
    class="head"
    aria-expanded={children ? open : undefined}
    disabled={!children}
    onclick={() => (open = !open)}
  >
    {#if pies}<span class="pies">{@render pies()}</span>{/if}
    <span class="text">
      <span class="title">{title}</span>
      <span class="num muted summary">{summary}</span>
    </span>
    {#if children}
      <svg class="chevron" class:open viewBox="0 0 24 24" aria-hidden="true">
        <path d="M6 9l6 6 6-6" />
      </svg>
    {/if}
  </button>
  {#if open && children}
    <div class="body">{@render children()}</div>
  {/if}
</section>

<style>
  section {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 0.5rem;
  }
  .head {
    all: unset;
    box-sizing: border-box;
    width: 100%;
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.5rem 0.75rem;
    cursor: pointer;
    border-radius: 0.5rem;
  }
  .head:disabled {
    cursor: default;
  }
  .head:not(:disabled):hover {
    background: var(--border);
  }
  .head:focus-visible {
    outline: 2px solid var(--cpu);
    outline-offset: -2px;
  }
  /* Room for two pies in every row, so the titles line up. */
  .pies {
    display: flex;
    gap: 0.5rem;
    flex-shrink: 0;
    width: 6.5rem;
  }
  .text {
    flex: 1;
    min-width: 0;
    display: grid;
    gap: 0.15rem;
  }
  .title {
    font-weight: 600;
  }
  .summary {
    font-size: 0.85rem;
    overflow-wrap: anywhere;
  }
  .chevron {
    width: 1.1rem;
    height: 1.1rem;
    flex-shrink: 0;
    fill: none;
    stroke: var(--muted);
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
    transition: transform 0.15s ease;
  }
  .chevron.open {
    transform: rotate(180deg);
  }
  .body {
    padding: 0 0.75rem 0.7rem;
  }
</style>
