// How numbers are written in the window.

const UNITS = ['B', 'KiB', 'MiB', 'GiB', 'TiB'];

/** Bytes in the largest unit that keeps the number at 1 or more, in powers
 *  of 1024 as KDE shows them: `1.5 GiB`. One decimal under 10, none above. */
export function bytes(n: number): string {
  let i = 0;
  while (n >= 1024 && i < UNITS.length - 1) {
    n /= 1024;
    i++;
  }
  const digits = i === 0 || n >= 10 ? 0 : 1;
  return `${n.toFixed(digits)} ${UNITS[i]}`;
}

/** Bytes per second: `3.2 MiB/s`. */
export function rate(n: number): string {
  return `${bytes(n)}/s`;
}

/** A share, 0 to 100: `12%`, or `0.4%` under 1 so a small one is not 0. */
export function pct(n: number): string {
  return n > 0 && n < 1 ? `${n.toFixed(1)}%` : `${Math.round(n)}%`;
}

/** The top of a chart's scale for byte values with no fixed top, such as
 *  disk rates: the largest value rounded up to 1, 2 or 5 times a power of
 *  ten of the unit `bytes` shows it in (`2 MiB`, `500 KiB`), and never under
 *  `floor`, so an idle disk does not fill the chart. */
export function niceMax(values: number[], floor: number): number {
  const top = Math.max(floor, 1, ...values);
  let unit = 1;
  while (top >= unit * 1024 && unit < 1024 ** (UNITS.length - 1)) unit *= 1024;
  const n = top / unit;
  const p = 10 ** Math.floor(Math.log10(n));
  for (const m of [1, 2, 5, 10]) {
    if (n <= m * p) return m * p * unit;
  }
  return 10 * p * unit;
}
