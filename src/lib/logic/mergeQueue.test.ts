import { describe, expect, it } from "vitest";
import { plan, step, task } from "./fixtures.test-helpers";
import { branch } from "./git.test-helpers";
import { queueColumns } from "./mergeQueue";

const link = (n: number) => ({
  planId: "login",
  step: n,
  stepTitle: null,
  done: false,
});

describe("queueColumns", () => {
  it("sorts branches into working, open, review, conflict and merged", () => {
    const p = plan([
      step(1),
      step(2, { doneInBranch: true }),
      step(3, { doneInBranch: true }),
    ]);
    const q = queueColumns(
      [
        branch("main"),
        branch("2o/login/step-1", { base: "main", task: link(1) }),
        branch("2o/login/step-2", { base: "main", task: link(2) }),
        branch("2o/login/step-3", {
          base: "main",
          task: link(3),
          conflict: { state: "conflicts", files: ["a.ts"] },
        }),
        branch("feat/old", { base: "main", mergedIntoBase: true }),
        branch("feat/idle", { base: "main", aheadBase: 2 }),
        branch("feat/fresh", { base: "main" }),
      ],
      [p],
      [task(1, "running")],
    );
    const names = (bs: { name: string }[]) => bs.map((b) => b.name);
    expect(names(q.working)).toEqual(["2o/login/step-1"]);
    expect(names(q.review)).toEqual(["2o/login/step-2"]);
    expect(names(q.conflict)).toEqual(["2o/login/step-3"]);
    expect(names(q.merged)).toEqual(["feat/old"]);
    expect(names(q.open)).toEqual(["feat/idle"]);
  });
});
