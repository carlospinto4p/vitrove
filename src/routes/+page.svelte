<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import type { Snapshot } from '../lib/bindings/Snapshot';
  import Chart from '../lib/Chart.svelte';
  import Programs from '../lib/Programs.svelte';
  import Section from '../lib/Section.svelte';
  import { bytes, niceMax, pct, rate } from '../lib/format';
  import { cpuRows, diskRows, gpuRows, memRows } from '../lib/view';

  /** How often the window asks for a new reading: as often as Rust reads. */
  const EVERY_MS = 1000;
  /** The disk chart's smallest top, so an idle disk is a flat line. */
  const DISK_FLOOR = 1024 ** 2;

  let snap = $state<Snapshot | null>(null);
  let error = $state('');

  async function read() {
    try {
      snap = await invoke<Snapshot>('snapshot');
      error = '';
    } catch (e) {
      error = String(e);
    }
  }

  onMount(() => {
    read();
    const id = setInterval(read, EVERY_MS);
    return () => clearInterval(id);
  });

  const h = $derived(snap?.history ?? []);
  const last = $derived(h.at(-1));
  const diskMax = $derived(niceMax(h.flatMap((p) => [p.read, p.write]), DISK_FLOOR));
</script>

<main>
  {#if error}
    <p class="error">Could not read the machine: {error}</p>
  {/if}
  {#if !snap || !last}
    <p class="muted">Reading…</p>
  {:else}
    <Section title="CPU" summary="{pct(last.cpu)} of {snap.cores} cores">
      <Chart max={100} series={[{ label: 'CPU', kind: 'cpu', values: h.map((p) => p.cpu) }]} />
      <Programs kind="cpu" rows={cpuRows(snap.cpu_top)} empty="Nothing is using the CPU." />
    </Section>

    <Section title="Memory" summary="{bytes(last.mem)} of {bytes(snap.mem_total)}">
      <Chart max={snap.mem_total}
        series={[{ label: 'Memory', kind: 'mem', values: h.map((p) => p.mem) }]} />
      <Programs kind="mem" rows={memRows(snap.mem_top, snap.mem_total)} empty="No programs read yet." />
    </Section>

    <Section title="Disk" summary="read {rate(last.read)} · write {rate(last.write)}">
      <Chart max={diskMax} series={[
        { label: 'Read', kind: 'read', values: h.map((p) => p.read) },
        { label: 'Write', kind: 'write', values: h.map((p) => p.write) },
      ]} />
      <p class="legend muted">
        <span class="key read"></span>read <span class="key write"></span>write
        <span class="num">· top {rate(diskMax)}</span>
      </p>
      <Programs kind="read" rows={diskRows(snap.disk_top)}
        empty="None of your programs is using the disks." />
      <ul class="spaces">
        {#each snap.spaces as s (s.mount)}
          <li>
            <span class="name" title={s.mount}>{s.mount}</span>
            <svg viewBox="0 0 100 1" preserveAspectRatio="none" aria-hidden="true">
              <rect width={s.total > 0 ? (s.used / s.total) * 100 : 0} height="1" />
            </svg>
            <span class="num">{bytes(s.used)} / {bytes(s.total)}</span>
          </li>
        {/each}
      </ul>
    </Section>

    {#if snap.gpu_name && snap.gpu_mem_total}
      <Section title="GPU"
        summary="{pct(last.gpu ?? 0)} · {bytes(last.gpu_mem ?? 0)} of {bytes(snap.gpu_mem_total)}">
        <Chart max={100} series={[
          { label: 'GPU busy', kind: 'gpu', values: h.map((p) => p.gpu) },
          { label: 'GPU memory', kind: 'gpu-mem',
            values: h.map((p) => (p.gpu_mem === null ? null : (p.gpu_mem * 100) / snap!.gpu_mem_total!)) },
        ]} />
        <p class="legend muted">
          <span class="key gpu"></span>busy <span class="key gpu-mem"></span>memory
          <span class="num">· {snap.gpu_name}</span>
        </p>
        <Programs kind="gpu" rows={gpuRows(snap.gpu_top)} empty="No program is using the GPU." />
      </Section>
    {:else}
      <Section title="GPU" summary="">
        <p class="muted">No NVIDIA GPU reading.</p>
      </Section>
    {/if}
  {/if}
</main>

<style>
  .error {
    color: #f28b82;
    margin: 0;
  }
  .legend {
    margin: 0.3rem 0 0;
    font-size: 0.85rem;
  }
  .key {
    display: inline-block;
    width: 0.6rem;
    height: 0.6rem;
    border-radius: 0.15rem;
    margin: 0 0.25rem 0 0.4rem;
  }
  .key:first-child {
    margin-left: 0;
  }
  .key.read { background: var(--read); }
  .key.write { background: var(--write); }
  .key.gpu { background: var(--gpu); }
  .key.gpu-mem { background: var(--gpu-mem); }
  .spaces {
    list-style: none;
    margin: 0.6rem 0 0;
    padding: 0.5rem 0 0;
    border-top: 1px solid var(--border);
    display: grid;
    gap: 0.2rem;
  }
  .spaces li {
    display: grid;
    /* Fixed, as in Programs.svelte; it holds `1023 GiB / 1023 GiB`. */
    grid-template-columns: 9rem 1fr 10.5rem;
    align-items: center;
    gap: 0.5rem;
  }
  .spaces .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .spaces svg {
    width: 100%;
    height: 0.5rem;
    background: var(--border);
    border-radius: 0.15rem;
  }
  .spaces rect {
    fill: var(--muted);
  }
  .spaces .num {
    text-align: right;
  }
</style>
