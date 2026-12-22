import { describe, expect, it } from "vitest";
import type { RepoSnapshot } from "$lib/types";
import type { Plan, PlanStep } from "$lib/types-plans";
import { branch } from "./git.test-helpers";
import { countDots, dotTooltip, miniCounts, miniState } from "./gitMini";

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

  it("summarizes non-zero counts into header dots", () => {
    const dots = countDots({ conflict: 1, merged: 2, done: 3, ready: 1 });
    expect(dots.map((d) => [d.key, d.count, d.title])).toEqual([
      ["conflict", 1, "1 conflict"],
      ["done", 5, "2 merged, 3 done"],
      ["ready", 1, "1 ready"],
    ]);
  });

  it("formats commit dot tooltips with branch, subject, and summary", () => {
    expect(dotTooltip([], "Initial commit")).toBe("Initial commit");
    expect(dotTooltip(["feat/x"], "Add graph")).toBe("feat/x\nAdd graph");
    expect(
      dotTooltip(["2o/a/step-1", "feat/x"], "Add graph", ["Summary text"]),
    ).toBe("2o/a/step-1, feat/x\nAdd graph\nSummary text");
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

describe("miniCounts", () => {
  const p = plan("login", [
    step(2, { dependsOn: [1] }),
    step(1, { done: true }),
    step(3, { dependsOn: [2] }),
    step(4),
  ]);

  it("derives plan step states without branches", () => {
    expect(miniCounts(snapOf(), [p])).toEqual({
      done: 1,
      ready: 2,
      blocked: 1,
    });
  });

  it("takes step state from the matching branch", () => {
    const counts = miniCounts(
      snapOf(
        branch("2o/login/step-2", { uncommitted: 3 }),
        branch("2o/login/step-3", { aheadBase: 1 }),
        branch("2o/login/step-4", { mergedIntoBase: true }),
        branch("2o/login/step-1", {
          conflict: { state: "conflicts", files: [] },
        }),
      ),
      [p],
    );
    expect(counts).toEqual({ conflict: 1, work: 1, commits: 1, merged: 1 });
  });

  it("counts active branches outside plans and ignores default and idle ones", () => {
    const counts = miniCounts(
      snapOf(
        branch("main", { aheadBase: 3 }),
        branch("feat/x", { uncommitted: 1 }),
        branch("2o/ghost/step-1", { aheadBase: 1 }),
        branch("old"),
      ),
      [p],
    );
    expect(counts).toEqual({
      done: 1,
      ready: 2,
      blocked: 1,
      work: 1,
      commits: 1,
    });
  });
});
