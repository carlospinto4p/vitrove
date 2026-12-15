import { describe, expect, it } from 'vitest';
import { areaPoints, HEIGHT, linePoints, SLOTS } from './chart';

describe('linePoints', () => {
  it('puts the newest value at the right edge', () => {
    expect(linePoints([0, 50, 100], 100)).toBe(
      `${SLOTS - 3},${HEIGHT} ${SLOTS - 2},30 ${SLOTS - 1},0`,
    );
  });

  it('draws missing values at zero and caps values over the top', () => {
    expect(linePoints([null, 300], 100)).toBe(`${SLOTS - 2},${HEIGHT} ${SLOTS - 1},0`);
  });

  it('draws everything at zero when the scale is zero', () => {
    expect(linePoints([5], 0)).toBe(`${SLOTS - 1},${HEIGHT}`);
  });
});

describe('areaPoints', () => {
  it('closes the line down to the bottom edge', () => {
    expect(areaPoints([100], 100)).toBe(
      `${SLOTS - 1},${HEIGHT} ${SLOTS - 1},0 ${SLOTS - 1},${HEIGHT}`,
    );
  });

  it('is empty with no values', () => {
    expect(areaPoints([], 100)).toBe('');
  });
});
