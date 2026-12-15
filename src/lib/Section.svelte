<script lang="ts">
  import type { Snippet } from 'svelte';

  let { title, summary, children }: { title: string; summary: string; children: Snippet } =
    $props();
</script>

<section>
  <header>
    <h2>{title}</h2>
    <span class="num muted">{summary}</span>
  </header>
  {@render children()}
</section>

<style>
  section {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 0.5rem;
    padding: 0.6rem 0.75rem 0.7rem;
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 0.5rem;
    margin-bottom: 0.4rem;
  }
  h2 {
    font-size: 1rem;
    margin: 0;
  }
</style>
