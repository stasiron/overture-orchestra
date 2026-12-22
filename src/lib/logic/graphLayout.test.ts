import { describe, expect, it } from "vitest";
import type { GraphCommit } from "$lib/types";
import { edgePath, layoutGraph } from "./graphLayout";

const c = (hash: string, parents: string[] = []): GraphCommit => ({
  hash,
  short: hash,
  parents,
  refs: [],
  remoteRefs: [],
  subject: hash,
  author: "a",
  timeMs: 0,
  kind: null,
});
const lanesOf = (l: ReturnType<typeof layoutGraph>) =>
  l.nodes.map((n) => [n.commit.hash, n.lane]);

describe("layoutGraph", () => {
  it("keeps a linear history on one line", () => {
    const l = layoutGraph([c("c3", ["c2"]), c("c2", ["c1"]), c("c1")], "c3");
    expect(lanesOf(l)).toEqual([
      ["c3", 0],
      ["c2", 0],
      ["c1", 0],
    ]);
    expect(l.edges.map((e) => [e.from, e.to, e.via])).toEqual([
      [0, 1, 0],
      [1, 2, 0],
    ]);
    expect(l.lanes).toBe(1);
  });
  it("draws a branch beside the main line and its merge back", () => {
    const l = layoutGraph(
      [c("M", ["m1", "b1"]), c("b1", ["m1"]), c("m1", ["m0"]), c("m0")],
      "M",
    );
    expect(lanesOf(l)).toEqual([
      ["M", 0],
      ["b1", 1],
      ["m1", 0],
      ["m0", 0],
    ]);
    const toB = l.edges.find((e) => e.from === 0 && e.to === 1)!;
    expect([toB.via, toB.toLane, toB.color]).toEqual([1, 1, 1]);
    const fork = l.edges.find((e) => e.from === 1)!;
    expect([fork.to, fork.via, fork.toLane]).toEqual([2, 1, 0]);
  });
  it("forks two branches from one commit and keeps the default branch in lane 0", () => {
    const l = layoutGraph(
      [c("x", ["f"]), c("y", ["f"]), c("h", ["f"]), c("f")],
      "h",
    );
    expect(lanesOf(l)).toEqual([
      ["x", 1],
      ["y", 2],
      ["h", 0],
      ["f", 0],
    ]);
    expect(l.lanes).toBe(3);
    expect(l.nodes[0].color).not.toBe(l.nodes[1].color);
  });
  it("runs edges to missing parents to the bottom", () => {
    const l = layoutGraph([c("a", ["zz"])]);
    expect(l.edges[0]).toMatchObject({ from: 0, to: 1, via: 0, toLane: 0 });
  });
});

describe("edgePath", () => {
  it("is straight in one lane and bends between lanes", () => {
    const base = { from: 0, fromLane: 0, via: 0, toLane: 0, color: 0 };
    expect(edgePath({ ...base, to: 3 }, 10, 20)).toBe(
      "M5,10 L5,30 L5,50 L5,70",
    );
    expect(edgePath({ ...base, to: 1, toLane: 1 }, 10, 20)).toBe(
      "M5,10 C5,20 15,20 15,30",
    );
  });
});
