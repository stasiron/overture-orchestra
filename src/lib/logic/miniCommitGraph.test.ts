import { describe, expect, it } from "vitest";
import type { GraphCommit } from "$lib/types";
import { layoutGraph } from "./graphLayout";
import { miniCommitGraph } from "./miniCommitGraph";

const c = (
  hash: string,
  parents: string[] = [],
  refs: string[] = [],
): GraphCommit => ({
  hash,
  short: hash,
  parents,
  refs,
  remoteRefs: [],
  subject: `subject ${hash}`,
  author: "a",
  timeMs: 0,
  kind: null,
});
const xs = (g: ReturnType<typeof miniCommitGraph>) => g.dots.map((d) => d.x);

/** Five step branches forked from `base` and merged into main one by one. */
const fiveMerged = () => [
  c("M5", ["M4", "b5"], ["main"]),
  c("M4", ["M3", "b4"]),
  c("M3", ["M2", "b3"]),
  c("M2", ["M1", "b2"]),
  c("M1", ["base", "b1"]),
  ...[5, 4, 3, 2, 1].map((i) => c(`b${i}`, ["base"], [`2o/x/step-${i}`])),
  c("base"),
];

describe("miniCommitGraph", () => {
  it("keeps a linear history on one line", () => {
    const g = miniCommitGraph(
      [c("c3", ["c2"], ["main"]), c("c2", ["c1"]), c("c1")],
      "c3",
    );
    expect([g.width, g.height]).toEqual([14, 60]);
    expect(g.dots.map((d) => [d.x, d.y])).toEqual([
      [7, 10],
      [7, 30],
      [7, 50],
    ]);
    expect(g.paths.map((p) => p.d)).toEqual(["M7,10 L7,30", "M7,30 L7,50"]);
    expect(g.dots[0]).toMatchObject({
      hash: "c3",
      tip: true,
      merge: false,
      refs: ["main"],
      title: "subject c3",
    });
    expect(g.dots[1].tip).toBe(false);
  });

  it("draws a branch and its merge in two colours", () => {
    const g = miniCommitGraph(
      [c("M", ["m1", "b1"]), c("b1", ["m1"]), c("m1")],
      "M",
    );
    expect(g.width).toBe(28);
    expect(xs(g)).toEqual([7, 21, 7]);
    expect(g.dots.map((d) => d.merge)).toEqual([true, false, false]);
    expect(g.dots.map((d) => d.color)).toEqual([0, 1, 0]);
    expect(g.paths.map((p) => p.color)).toEqual([0, 1, 1]);
  });

  it("draws five branches merged into one, coloured as in the Git tab", () => {
    const commits = fiveMerged();
    const g = miniCommitGraph(commits, "M5");
    expect(g.width).toBe(6 * 14);
    expect(g.dots.filter((d) => d.merge)).toHaveLength(5);
    expect(new Set(g.dots.slice(5, 10).map((d) => d.x)).size).toBe(5);
    expect(g.dots.map((d) => d.color)).toEqual(
      layoutGraph(commits, "M5").nodes.map((n) => n.color),
    );
  });

  it("cuts empty lanes off the left", () => {
    // The default branch head is older than the rows, so its reserved lane stays empty.
    const g = miniCommitGraph([c("f2", ["f1"]), c("f1", ["f0"])], "old");
    expect(g.width).toBe(14);
    expect(xs(g)).toEqual([7, 7]);
    expect(g.paths[0].d).toBe("M7,10 L7,30");
  });

  it("keeps the default lane while a line still runs in it", () => {
    const g = miniCommitGraph([c("M", ["f1", "old"])], "old");
    expect(g.width).toBe(28);
    expect(xs(g)).toEqual([21]);
  });

  it("limits the rows and runs lines to the bottom", () => {
    const commits = Array.from({ length: 30 }, (_, i) =>
      c(`c${i}`, [`c${i + 1}`]),
    );
    const g = miniCommitGraph(commits, "c0");
    expect(g.dots).toHaveLength(16);
    expect(g.height).toBe(320);
    expect(g.paths.at(-1)!.d).toBe("M7,310 L7,330");
    expect(miniCommitGraph(commits, "c0", 3).dots).toHaveLength(3);
  });

  it("narrows the lanes to fit the panel", () => {
    const tips = Array.from({ length: 26 }, (_, i) => c(`t${i}`, ["base"]));
    const g = miniCommitGraph(tips, undefined, 30);
    expect(g.width).toBe(260);
    expect(xs(g).slice(0, 2)).toEqual([5, 15]);
  });

  it("is empty for no commits", () => {
    const empty = { width: 0, height: 0, paths: [], dots: [] };
    expect(miniCommitGraph([])).toEqual(empty);
    expect(miniCommitGraph([], "h")).toEqual(empty);
  });
});
