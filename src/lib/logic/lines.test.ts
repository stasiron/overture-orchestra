import { describe, expect, it } from "vitest";
import { plan, step } from "./fixtures.test-helpers";
import { curve, edges } from "./lines";

describe("dependency lines", () => {
  it("connects each dependency to its step", () => {
    const p = plan([
      step(1),
      step(2, { dependsOn: [1, 2, 9] }),
      step(3, { dependsOn: [1, 2] }),
    ]);
    expect(edges(p)).toEqual([
      [1, 2],
      [1, 3],
      [2, 3],
    ]);
  });
  it("draws from the right edge to the left edge", () => {
    expect(
      curve({ x: 0, y: 0, w: 100, h: 30 }, { x: 200, y: 100, w: 100, h: 80 }),
    ).toBe("M100,15 C150,15 150,124 200,124");
  });
});
