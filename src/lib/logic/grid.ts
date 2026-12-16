export interface GridLayout {
  cols: number;
  rows: number;
  /** Pixel height of every row; rows never get smaller than the minimum. */
  rowHeight: number;
  /** Columns the last terminal spans, so a short last row has no hole. */
  lastSpan: number;
  /** true when the rows do not fit and the grid scrolls. */
  scrolls: boolean;
}

export const MIN_CELL_W = 420;
export const MIN_CELL_H = 240;
export const GAP = 8;
/** Width/height ratio that keeps terminal text readable. */
const TARGET_RATIO = 1.6;
/** Cost of an empty slot in the last row, relative to the shape cost. */
const EMPTY_COST = 0.3;

function cellHeight(height: number, rows: number): number {
  return (height - GAP * (rows - 1)) / rows;
}

/** Lower is better: cells close to the target shape, few empty slots. */
function cost(n: number, cols: number, width: number, height: number): number {
  const rows = Math.ceil(n / cols);
  const w = (width - GAP * (cols - 1)) / cols;
  const h = Math.max(MIN_CELL_H, cellHeight(height, rows));
  const empty = cols * rows - n;
  return Math.abs(Math.log(w / h / TARGET_RATIO)) + (EMPTY_COST * empty) / cols;
}

/**
 * Tiles `n` terminals in a `width`×`height` area: picks the column count whose cells
 * are closest to a readable shape, never narrower than the minimum; extra rows scroll.
 */
export function gridLayout(
  n: number,
  width: number,
  height: number,
): GridLayout {
  if (n <= 0) {
    return { cols: 0, rows: 0, rowHeight: height, lastSpan: 1, scrolls: false };
  }
  const maxCols = Math.max(1, Math.floor((width + GAP) / (MIN_CELL_W + GAP)));
  let cols = 1;
  for (let c = 2; c <= Math.min(n, maxCols); c++) {
    if (cost(n, c, width, height) < cost(n, cols, width, height)) cols = c;
  }
  const rows = Math.ceil(n / cols);
  const fit = cellHeight(height, rows);
  const rowHeight = Math.max(MIN_CELL_H, Math.floor(fit));
  const inLastRow = n - (rows - 1) * cols;
  return {
    cols,
    rows,
    rowHeight,
    lastSpan: cols - inLastRow + 1,
    scrolls: fit < MIN_CELL_H,
  };
}

export interface GroupLayout {
  cols: number;
  lastSpan: number;
}

export interface GroupedLayout {
  groups: GroupLayout[];
  rowHeight: number;
  scrolls: boolean;
}

/**
 * Several groups (one per project), each with its own header and columns, sharing
 * one row height so the whole area is filled; below the minimum the area scrolls.
 */
export function groupedLayout(
  counts: number[],
  width: number,
  height: number,
  headerHeight: number,
): GroupedLayout {
  const groups = counts.map((n) => {
    const g = gridLayout(n, width, height);
    return { cols: g.cols, lastSpan: g.lastSpan, rows: g.rows };
  });
  const rows = groups.reduce((sum, g) => sum + g.rows, 0);
  const free =
    height - counts.length * headerHeight - GAP * Math.max(0, rows - 1);
  const fit = rows > 0 ? free / rows : height;
  return {
    groups: groups.map(({ cols, lastSpan }) => ({ cols, lastSpan })),
    rowHeight: Math.max(MIN_CELL_H, Math.floor(fit)),
    scrolls: fit < MIN_CELL_H,
  };
}
