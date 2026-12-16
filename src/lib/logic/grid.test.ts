import { describe, expect, it } from "vitest";
import { MIN_CELL_H, gridLayout, groupedLayout } from "./grid";

describe("gridLayout", () => {
  it("handles no terminals", () => {
    expect(gridLayout(0, 1600, 900).cols).toBe(0);
  });

  it("gives one terminal the whole area", () => {
    const g = gridLayout(1, 1600, 900);
    expect([g.cols, g.rows, g.rowHeight, g.scrolls]).toEqual([
      1,
      1,
      900,
      false,
    ]);
  });

  it("puts two terminals side by side on a wide area", () => {
    expect(gridLayout(2, 1600, 900).cols).toBe(2);
  });

  it("stacks them when the area is too narrow for two columns", () => {
    const g = gridLayout(2, 700, 900);
    expect([g.cols, g.rows]).toEqual([1, 2]);
  });

  it("lets the last terminal fill a short last row", () => {
    const g = gridLayout(3, 1600, 900);
    expect([g.cols, g.rows, g.lastSpan]).toEqual([2, 2, 2]);
    expect(gridLayout(4, 1600, 900).lastSpan).toBe(1);
  });

  it("uses more columns on very wide screens", () => {
    expect(gridLayout(6, 2500, 1000).cols).toBe(3);
  });

  it("scrolls instead of shrinking below the minimum height", () => {
    const g = gridLayout(15, 1600, 900);
    expect(g.cols).toBe(3);
    expect(g.rows).toBe(5);
    expect(g.rowHeight).toBe(MIN_CELL_H);
    expect(g.scrolls).toBe(true);
  });
});

describe("groupedLayout", () => {
  it("shares the height between groups", () => {
    const g = groupedLayout([2, 1], 1600, 900, 30);
    expect(g.groups.map((x) => x.cols)).toEqual([2, 1]);
    expect(g.rowHeight).toBe(Math.floor((900 - 60 - 8) / 2));
    expect(g.scrolls).toBe(false);
  });

  it("scrolls when the groups need more rows than fit", () => {
    const g = groupedLayout([3, 3, 3], 1000, 800, 30);
    expect(g.rowHeight).toBe(MIN_CELL_H);
    expect(g.scrolls).toBe(true);
  });
});
