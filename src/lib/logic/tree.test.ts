import { describe, expect, it } from "vitest";
import { deriveStates } from "./board";
import { plan, step } from "./fixtures.test-helpers";
import {
  ancestorsOf,
  dependents,
  descendantsOf,
  highlighted,
  layerOf,
  layers,
  readyNow,
  unlocks,
} from "./tree";

// 1 → 2 → 4, 1 → 3 → 4, 5 alone, 6 waits for 2 and 5.
const tree = () =>
  plan([
    step(1, { done: true }),
    step(2, { dependsOn: [1] }),
    step(3, { dependsOn: [1] }),
    step(4, { dependsOn: [2, 3] }),
    step(5),
    step(6, { dependsOn: [2, 5] }),
  ]);

describe("tree", () => {
  it("puts steps into layers by their deepest dependency", () => {
    expect(layerOf(tree())).toEqual({ 1: 0, 2: 1, 3: 1, 4: 2, 5: 0, 6: 2 });
    expect(layers(tree()).map((l) => l.map((s) => s.id))).toEqual([
      [1, 5],
      [2, 3],
      [4, 6],
    ]);
  });
  it("survives cycles and missing steps", () => {
    const p = plan([
      step(1, { dependsOn: [2] }),
      step(2, { dependsOn: [1, 9] }),
    ]);
    expect(Object.keys(layerOf(p))).toEqual(["1", "2"]);
  });
  it("knows who waits for whom", () => {
    expect(dependents(tree())).toEqual({
      1: [2, 3],
      2: [4, 6],
      3: [4],
      4: [],
      5: [6],
      6: [],
    });
    expect([...ancestorsOf(tree(), 4)].sort()).toEqual([1, 2, 3]);
    expect([...descendantsOf(tree(), 1)].sort()).toEqual([2, 3, 4, 6]);
  });
  it("tells what merging a step unlocks", () => {
    const p = tree();
    expect(unlocks(p, 1)).toEqual([2, 3]);
    expect(unlocks(p, 2)).toEqual([]);
    p.steps[2].done = true;
    p.steps[4].done = true;
    expect(unlocks(p, 2)).toEqual([4, 6]);
  });
  it("highlights what must be done first on hover, the whole path on select", () => {
    const sorted = (s: Set<number> | null) => (s ? [...s].sort() : null);
    expect(sorted(highlighted(tree(), null, [4]))).toEqual([1, 2, 3, 4]);
    expect(sorted(highlighted(tree(), null, [2, 3]))).toEqual([1, 2, 3]);
    expect(sorted(highlighted(tree(), 2, null))).toEqual([1, 2, 4, 6]);
    expect(sorted(highlighted(tree(), 2, [5]))).toEqual([5]);
    expect(highlighted(tree(), null, [])).toBeNull();
  });
  it("lists what can start now", () => {
    const p = tree();
    expect(readyNow(p, deriveStates(p, [])).map((s) => s.id)).toEqual([
      2, 3, 5,
    ]);
  });
});
