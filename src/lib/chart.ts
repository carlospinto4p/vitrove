// The shape of a chart line, apart from drawing it.

/** The chart's width in readings: the history's length (`history::LEN` in
 *  `src-tauri/src/history.rs`), so 5 minutes at one reading a second. */
export const SLOTS = 300;
export const HEIGHT = 60;

/** SVG polyline points for `values` on a chart `SLOTS` wide and `HEIGHT`
 *  high, newest at the right edge, so a short history fills from the
 *  right. A missing value breaks nothing: it is drawn at zero. Values over
 *  `max` are drawn at the top. */
export function linePoints(values: (number | null)[], max: number): string {
  const start = SLOTS - values.length;
  return values
    .map((v, i) => {
      const share = max > 0 ? Math.min(Math.max((v ?? 0) / max, 0), 1) : 0;
      const y = HEIGHT - share * HEIGHT;
      return `${start + i},${+y.toFixed(2)}`;
    })
    .join(' ');
}

/** `linePoints` closed down to the bottom edge, to fill the area under it. */
export function areaPoints(values: (number | null)[], max: number): string {
  if (values.length === 0) return '';
  const start = SLOTS - values.length;
  return `${start},${HEIGHT} ${linePoints(values, max)} ${SLOTS - 1},${HEIGHT}`;
}

/** A pie's radius: its circle is then 100 long, so a share in percent is
 *  the length of its arc. */
export const PIE_R = 50 / Math.PI;

/** The SVG `stroke-dasharray` that draws `share` (0 to 1) of a pie's circle
 *  and leaves the rest empty. A share outside 0 to 1 is drawn at the
 *  nearest end. */
export function pieDash(share: number): string {
  const arc = +(Math.min(Math.max(share, 0), 1) * 100).toFixed(2);
  return `${arc} ${+(100 - arc).toFixed(2)}`;
}
