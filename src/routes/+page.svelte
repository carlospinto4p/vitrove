<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import type { Snapshot } from '../lib/bindings/Snapshot';
  import Chart from '../lib/Chart.svelte';
  import Pie from '../lib/Pie.svelte';
  import Programs from '../lib/Programs.svelte';
  import Section from '../lib/Section.svelte';
  import { bytes, niceMax, pct, rate } from '../lib/format';
  import { cpuRows, diskRows, gpuRows, mainSpace, memRows, share } from '../lib/view';

  /** How often the popup asks for a new reading: as often as Rust reads. */
  const EVERY_MS = 1000;
  /** The disk chart's smallest top, so an idle disk is a flat line. */
  const DISK_FLOOR = 1024 ** 2;

  let snap = $state<Snapshot | null>(null);
  let error = $state('');
  let main = $state<HTMLElement>();

  // The popup is as tall as its content: a section opening or closing
  // resizes it (src-tauri/src/window.rs keeps it beside the tray icon).
  $effect(() => {
    if (!main) return;
    const el = main;
    const fit = () =>
      invoke('fit', { height: el.getBoundingClientRect().height }).catch((e) =>
        console.warn('could not resize the popup:', e),
      );
    const ro = new ResizeObserver(fit);
    ro.observe(el);
    return () => ro.disconnect();
  });

  const hide = (why: string) =>
    invoke('hide', { why }).catch((err) => console.warn('could not hide the popup:', err));

  function onkeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') hide('Escape');
  }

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
  const diskMax = $derived(
    niceMax(
      h.flatMap((p) => [p.read, p.write]),
      DISK_FLOOR,
    ),
  );
  const space = $derived(mainSpace(snap?.spaces ?? []));
</script>

<svelte:window {onkeydown} />

<main bind:this={main}>
  {#if error}
    <p class="error">Could not read the machine: {error}</p>
  {/if}
  {#if !snap || !last}
    <p class="muted">Reading…</p>
  {:else}
    <Section title="CPU" summary="{pct(last.cpu)} of {snap.cores} cores">
      {#snippet pies()}
        <Pie kind="cpu" label="CPU" share={last.cpu / 100} />
      {/snippet}
      <Chart max={100} series={[{ label: 'CPU', kind: 'cpu', values: h.map((p) => p.cpu) }]} />
      <Programs kind="cpu" rows={cpuRows(snap.cpu_top)} empty="Nothing is using the CPU." />
    </Section>

    <Section title="Memory" summary="{bytes(last.mem)} of {bytes(snap.mem_total)}">
      {#snippet pies()}
        <Pie kind="mem" label="Memory" share={share(last.mem, snap!.mem_total)} />
      {/snippet}
      <Chart
        max={snap.mem_total}
        series={[{ label: 'Memory', kind: 'mem', values: h.map((p) => p.mem) }]}
      />
      <Programs
        kind="mem"
        rows={memRows(snap.mem_top, snap.mem_total)}
        empty="No programs read yet."
      />
    </Section>

    <Section
      title="Disk"
      summary="read {rate(last.read)} · write {rate(last.write)}{space
        ? ` · ${space.mount} ${bytes(space.used)} of ${bytes(space.total)}`
        : ''}"
    >
      {#snippet pies()}
        <Pie kind="disk" label="Disk busy" caption="busy" share={last.disk_busy / 100} />
        {#if space}
          <Pie
            kind="space"
            label="Space used on {space.mount}"
            caption="space"
            share={share(space.used, space.total)}
          />
        {/if}
      {/snippet}
      <Chart
        max={diskMax}
        series={[
          { label: 'Read', kind: 'read', values: h.map((p) => p.read) },
          { label: 'Write', kind: 'write', values: h.map((p) => p.write) },
        ]}
      />
      <p class="legend muted">
        <span class="key read"></span>read <span class="key write"></span>write
        <span class="num">· top {rate(diskMax)}</span>
      </p>
      <Programs
        kind="read"
        rows={diskRows(snap.disk_top)}
        empty="None of your programs is using the disks."
      />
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
      <Section
        title="GPU"
        summary="{pct(last.gpu ?? 0)} · {bytes(last.gpu_mem ?? 0)} of {bytes(snap.gpu_mem_total)}"
      >
        {#snippet pies()}
          <Pie kind="gpu" label="GPU busy" caption="busy" share={(last.gpu ?? 0) / 100} />
          <Pie
            kind="gpu-mem"
            label="GPU memory"
            caption="memory"
            share={share(last.gpu_mem ?? 0, snap!.gpu_mem_total!)}
          />
        {/snippet}
        <Chart
          max={100}
          series={[
            { label: 'GPU busy', kind: 'gpu', values: h.map((p) => p.gpu) },
            {
              label: 'GPU memory',
              kind: 'gpu-mem',
              values: h.map((p) =>
                p.gpu_mem === null ? null : (p.gpu_mem * 100) / snap!.gpu_mem_total!,
              ),
            },
          ]}
        />
        <p class="legend muted">
          <span class="key gpu"></span>busy <span class="key gpu-mem"></span>memory
          <span class="num">· {snap.gpu_name}</span>
        </p>
        <Programs kind="gpu" rows={gpuRows(snap.gpu_top)} empty="No program is using the GPU." />
      </Section>
    {:else}
      <Section title="GPU" summary="No NVIDIA GPU reading." />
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
  .key.read {
    background: var(--read);
  }
  .key.write {
    background: var(--write);
  }
  .key.gpu {
    background: var(--gpu);
  }
  .key.gpu-mem {
    background: var(--gpu-mem);
  }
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
