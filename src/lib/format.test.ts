import { describe, expect, it } from 'vitest';
import { bytes, niceMax, pct, rate } from './format';

describe('bytes', () => {
  it('picks the unit and the decimals, in powers of 1024', () => {
    expect(bytes(0)).toBe('0 B');
    expect(bytes(1023)).toBe('1023 B');
    expect(bytes(1536)).toBe('1.5 KiB');
    expect(bytes(48 * 1024 ** 2)).toBe('48 MiB');
    // A machine's MemTotal of 65739108 kB (KiB, in /proc/meminfo) is
    // 62.7 GiB.
    expect(bytes(65_739_108 * 1024)).toBe('63 GiB');
  });

  it('stops at the largest unit', () => {
    expect(bytes(5000 * 1024 ** 4)).toBe('5000 TiB');
  });
});

describe('rate', () => {
  it('is bytes per second', () => {
    expect(rate(3.2 * 1024 ** 2)).toBe('3.2 MiB/s');
  });
});

describe('pct', () => {
  it('rounds, but keeps a decimal under 1', () => {
    expect(pct(12.4)).toBe('12%');
    expect(pct(0.42)).toBe('0.4%');
    expect(pct(0)).toBe('0%');
  });
});

describe('niceMax', () => {
  const MiB = 1024 ** 2;

  it('rounds up to 1, 2 or 5 times a power of ten of the shown unit', () => {
    expect(niceMax([130], 1)).toBe(200);
    expect(niceMax([3.1 * MiB], 1)).toBe(5 * MiB);
    expect(niceMax([MiB], 1)).toBe(MiB);
    expect(niceMax([60 * 1024], 1)).toBe(100 * 1024);
    expect(niceMax([600 * 1024], 1)).toBe(1000 * 1024);
  });

  it('never goes under the floor', () => {
    expect(niceMax([0, 0], MiB)).toBe(MiB);
    expect(niceMax([], MiB)).toBe(MiB);
  });
});
