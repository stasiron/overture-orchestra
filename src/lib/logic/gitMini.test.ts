import { describe, expect, it } from "vitest";
import type { RepoSnapshot, SessionInfo } from "$lib/types";
import type { Plan, PlanStep } from "$lib/types-plans";
import { branch } from "./git.test-helpers";
import { countDots, miniState, nodeGlyph } from "./gitMini";
import { miniGraph, type MiniNode } from "./gitMiniGraph";

describe("mini git", () => {
  it("names each branch state", () => {
    expect(miniState(branch("b", { uncommitted: 6 }))?.label).toBe("6 files");
    expect(miniState(branch("b", { aheadBase: 1 }))?.label).toBe("1 commit");
    expect(miniState(branch("b", { mergedIntoBase: true }))?.state).toBe(
      "merged",
    );
    expect(miniState(branch("b", { worktreePath: "C:/wt" }))?.label).toBe(
      "starting",
    );
    const clash = branch("b", {
      conflictsWith: [{ branch: "x", files: ["a"] }],
    });
    expect(miniState(clash)?.state).toBe("conflict");
    expect(miniState(branch("b"))).toBeNull();
  });

  it("picks node glyphs and summarizes non-zero counts into dots", () => {
    const n = (state: MiniNode["state"], step?: number): MiniNode => ({
      key: "k",
      step,
      state,
      running: false,
      title: "t",
    });
    expect(nodeGlyph(n("conflict", 2))).toBe("!");
    expect(nodeGlyph(n("merged", 3))).toBe("✓");
    expect(nodeGlyph(n("work", 4))).toBe("4");
    expect(nodeGlyph(n("commits"))).toBe("");
    const dots = countDots({ conflict: 1, merged: 2, done: 3, ready: 1 });
    expect(dots.map((d) => [d.key, d.count, d.title])).toEqual([
      ["conflict", 1, "1 conflict"],
      ["done", 5, "2 merged, 3 done"],
      ["ready", 1, "1 ready"],
    ]);
  });
});

const step = (id: number, p: Partial<PlanStep> = {}): PlanStep =>
  ({ id, title: "t", dependsOn: [], done: false, ...p }) as PlanStep;
const plan = (slug: string, steps: PlanStep[]) =>
  ({ id: slug, slug, steps }) as unknown as Plan;
const snapOf = (...bs: ReturnType<typeof branch>[]) =>
  [
    { repo: "r", defaultBranch: "main", branches: bs },
  ] as unknown as RepoSnapshot[];
const sess = (planId: string, st: number, status: string) =>
  ({ planId, step: st, status }) as unknown as SessionInfo;

describe("miniGraph", () => {
  const p = plan("login", [
    step(2, { dependsOn: [1] }),
    step(1, { done: true }),
    step(3, { dependsOn: [2] }),
    step(4),
  ]);

  it("orders steps by id and derives plan states without branches", () => {
    const g = miniGraph(snapOf(), [p], []);
    expect(g.rows[0].nodes.map((n) => [n.step, n.state])).toEqual([
      [1, "done"],
      [2, "ready"],
      [3, "blocked"],
      [4, "ready"],
    ]);
    expect(g.counts).toEqual({ done: 1, ready: 2, blocked: 1 });
    expect(g.rows[0].nodes[2].title).toBe("Step 3: blocked");
  });

  it("takes the state from the step branch and names it in the title", () => {
    const g = miniGraph(
      snapOf(
        branch("2o/login/step-2", { uncommitted: 3 }),
        branch("2o/login/step-3", { aheadBase: 1 }),
        branch("2o/login/step-4", { mergedIntoBase: true }),
        branch("2o/login/step-1", {
          conflict: { state: "conflicts", files: [] },
        }),
      ),
      [p],
      [],
    );
    expect(g.rows[0].nodes.map((n) => n.state)).toEqual([
      "conflict",
      "work",
      "commits",
      "merged",
    ]);
    expect(g.rows[0].nodes[1].title).toContain("2o/login/step-2");
  });

  it("marks running only for a running session of that step", () => {
    const g = miniGraph(
      snapOf(),
      [p],
      [sess("login", 2, "running"), sess("login", 4, "waiting")],
    );
    expect(g.rows[0].nodes.map((n) => n.running)).toEqual([
      false,
      true,
      false,
      false,
    ]);
  });

  it("puts branches outside the plans in an other row, work or commits only", () => {
    const g = miniGraph(
      snapOf(
        branch("main", { aheadBase: 3 }),
        branch("feat/x", { uncommitted: 1 }),
        branch("2o/ghost/step-1", { aheadBase: 1 }),
        branch("old"),
      ),
      [p],
      [],
    );
    const other = g.rows.find((r) => r.key === "other");
    expect(other?.label).toBe("other");
    expect(other?.nodes.map((n) => n.title).sort()).toEqual([
      "2o/ghost/step-1 — 1 commit",
      "feat/x — 1 file",
    ]);
    expect(g.rows).toHaveLength(2);
  });

  it("limits rows to 4 and nodes to 12", () => {
    const big = plan(
      "a-very-long-plan-slug",
      Array.from({ length: 15 }, (_, i) => step(i + 1)),
    );
    const many = Array.from({ length: 5 }, (_, i) => plan(`p${i}`, [step(1)]));
    const g = miniGraph(snapOf(), [big, ...many], []);
    expect(g.rows).toHaveLength(4);
    expect(g.moreRows).toBe(2);
    expect(g.rows[0].nodes).toHaveLength(12);
    expect(g.rows[0].more).toBe(3);
    expect(g.rows[0].label).toBe("a-very-long-pl");
    expect(g.counts.ready).toBe(20);
  });
});
