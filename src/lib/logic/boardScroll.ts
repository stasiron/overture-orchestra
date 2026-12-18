/**
 * Horizontal scroll that shows half of the previous wave, the whole active wave,
 * the whole next wave and half of the one after. The first wave sits at the left edge.
 */
export function scrollLeftFor(
  columnLefts: number[],
  columnWidth: number,
  active: number,
): number {
  if (columnLefts.length === 0 || active <= 0) return 0;
  const i = Math.min(active, columnLefts.length - 1);
  const gap = Math.max(0, columnLefts[i] - columnLefts[i - 1] - columnWidth);
  return Math.max(0, columnLefts[i] - gap - columnWidth / 2);
}

/** The active wave is the first one that is not closed (the last one when all are closed). */
export function activeWave(closed: boolean[]): number {
  const i = closed.findIndex((c) => !c);
  return i === -1 ? Math.max(0, closed.length - 1) : i;
}
