// What the popup shows, worked out from a snapshot apart from drawing it.

import type { GpuUsage } from './bindings/GpuUsage';
import type { Space } from './bindings/Space';
import type { Usage } from './bindings/Usage';
import type { Row } from './Programs.svelte';
import { bytes, pct, rate } from './format';

/** `part` as a share of `total`, 0 to 1; 0 while the total is unknown. */
export function share(part: number, total: number): number {
  return total > 0 ? Math.min(Math.max(part / total, 0), 1) : 0;
}

/** The filesystem the disk pie shows: the one mounted at `/`, else the
 *  largest. */
export function mainSpace(spaces: Space[]): Space | undefined {
  return (
    spaces.find((s) => s.mount === '/') ??
    spaces.reduce<Space | undefined>((a, s) => (!a || s.total > a.total ? s : a), undefined)
  );
}

/** CPU rows: each a share of all cores, so they add up to the total. */
export function cpuRows(top: Usage[]): Row[] {
  return top.map((u) => ({ ...base(u), share: u.value / 100, text: pct(u.value) }));
}

/** Memory rows, as a share of the machine's memory. */
export function memRows(top: Usage[], total: number): Row[] {
  return top.map((u) => ({
    ...base(u),
    share: total > 0 ? u.value / total : 0,
    text: bytes(u.value),
  }));
}

/** Disk rows. A rate has no top, so the bars compare the programs with the
 *  busiest one. */
export function diskRows(top: Usage[]): Row[] {
  const most = Math.max(0, ...top.map((u) => u.value));
  return top.map((u) => ({
    ...base(u),
    share: most > 0 ? u.value / most : 0,
    text: rate(u.value),
  }));
}

/** GPU rows: the bar is the share of the GPU's time, the text adds its
 *  memory. */
export function gpuRows(top: GpuUsage[]): Row[] {
  return top.map((g) => ({
    name: g.name,
    procs: g.procs,
    share: g.busy / 100,
    text: `${g.busy}% · ${bytes(g.mem)}`,
  }));
}

function base(u: Usage) {
  return { name: u.name, procs: u.procs };
}
