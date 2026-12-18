import { describe, expect, it } from "vitest";
import { activeWave, scrollLeftFor } from "./boardScroll";

const lefts = [0, 318, 636, 954, 1272];

describe("scrollLeftFor", () => {
  it("starts the first wave at the left edge", () => {
    expect(scrollLeftFor(lefts, 270, 0)).toBe(0);
  });
  it("shows half of the previous wave before the active one", () => {
    // previous column ends at 588 (636 - 48 gap); half of it is visible
    expect(scrollLeftFor(lefts, 270, 2)).toBe(636 - 48 - 135);
  });
  it("never goes below 0", () => {
    expect(scrollLeftFor(lefts, 270, 1)).toBe(135);
    expect(scrollLeftFor([0, 100], 270, 1)).toBe(0);
  });
  it("handles empty input and out-of-range waves", () => {
    expect(scrollLeftFor([], 270, 3)).toBe(0);
    expect(scrollLeftFor(lefts, 270, 99)).toBe(scrollLeftFor(lefts, 270, 4));
    expect(scrollLeftFor(lefts, 270, -1)).toBe(0);
  });
});

describe("activeWave", () => {
  it("is the first unclosed wave", () => {
    expect(activeWave([true, true, false, false])).toBe(2);
  });
  it("is the last wave when all are closed", () => {
    expect(activeWave([true, true])).toBe(1);
    expect(activeWave([])).toBe(0);
  });
});
