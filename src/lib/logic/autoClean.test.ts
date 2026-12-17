import { describe, expect, it } from "vitest";
import type { RepoSnapshot, TaskLink } from "$lib/types";
import { autoCleanItems } from "./autoClean";
import { task } from "./fixtures.test-helpers";
import { branch } from "./git.test-helpers";

const link = (done: boolean): TaskLink => ({
  planId: "login",
  step: 1,
  stepTitle: null,
  done,
});
const merged = { base: "main", mergedIntoBase: true };

describe("auto cleanup", () => {
  it("removes only merged, finished, clean and idle step branches", () => {
    const snap = {
      repo: "",
      branches: [
        branch("2o/login/step-1", {
          ...merged,
          task: link(true),
          worktreePath: "C:\\wt\\1",
        }),
        branch("2o/login/step-2", { ...merged, task: link(false) }),
        branch("2o/login/step-3", { ...merged, uncommitted: 1 }),
        branch("2o/login/step-4", { ...merged, worktreePath: "C:/wt" }),
        branch("2o/login/step-5", { base: "main", aheadBase: 2 }),
        branch("feat/x", merged),
        branch("2o/login/step-6", { ...merged, isCurrent: true }),
        branch("2o/login/step-7", merged),
      ],
    } as unknown as RepoSnapshot;
    const live = { ...task(4, "waiting"), cwd: "c:/WT/" };
    expect(autoCleanItems(snap, [live])).toEqual([
      { branch: "2o/login/step-1", base: "main", worktreePath: "C:\\wt\\1" },
      { branch: "2o/login/step-7", base: "main", worktreePath: null },
    ]);
  });
});
