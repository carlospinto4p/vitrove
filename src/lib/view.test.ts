import { describe, expect, it } from 'vitest';
import { cpuRows, diskRows, gpuRows, mainSpace, memRows, share } from './view';

describe('share', () => {
  it('is the part over the total, kept within 0 to 1', () => {
    expect(share(15, 60)).toBe(0.25);
    expect(share(90, 60)).toBe(1);
    expect(share(5, 0)).toBe(0);
  });
});

describe('mainSpace', () => {
  const s = (mount: string, total: number) => ({ mount, used: 0, total });

  it('is the root filesystem', () => {
    expect(mainSpace([s('/boot', 1), s('/', 5), s('/mnt/data', 9)])?.mount).toBe('/');
  });

  it('is the largest one when nothing is mounted at the root', () => {
    expect(mainSpace([s('/boot', 1), s('/mnt/data', 9), s('/srv', 4)])?.mount).toBe('/mnt/data');
    expect(mainSpace([])).toBeUndefined();
  });
});

const u = (name: string, value: number, procs = 1) => ({ name, value, procs });

describe('cpuRows', () => {
  it('is a share of all cores', () => {
    expect(cpuRows([u('firefox', 12.4, 9)])).toEqual([
      { name: 'firefox', procs: 9, share: 0.124, text: '12%' },
    ]);
  });
});

describe('memRows', () => {
  it('is a share of the machine memory', () => {
    expect(memRows([u('code', 2 * 1024 ** 3)], 8 * 1024 ** 3)).toEqual([
      { name: 'code', procs: 1, share: 0.25, text: '2.0 GiB' },
    ]);
  });

  it('has no bar before the total is known', () => {
    expect(memRows([u('code', 5)], 0)[0].share).toBe(0);
  });
});

describe('diskRows', () => {
  it('compares with the busiest program', () => {
    const rows = diskRows([u('dnf', 4 * 1024 ** 2), u('baloo', 1024 ** 2)]);
    expect(rows.map((r) => r.share)).toEqual([1, 0.25]);
    expect(rows[0].text).toBe('4.0 MiB/s');
  });
});

describe('gpuRows', () => {
  it('shows the share of time and the memory', () => {
    expect(gpuRows([{ name: 'kwin_wayland', mem: 48 * 1024 ** 2, busy: 3, procs: 1 }])).toEqual([
      { name: 'kwin_wayland', procs: 1, share: 0.03, text: '3% · 48 MiB' },
    ]);
  });
});
