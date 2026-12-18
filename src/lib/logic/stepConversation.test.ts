import { describe, expect, it } from "vitest";
import { task } from "./fixtures.test-helpers";
import { branch } from "./git.test-helpers";
import { canContinue } from "./stepConversation";

describe("continue a step conversation", () => {
  const inWorktree = branch("2o/login/step-1", { worktreePath: "C:/wt/1" });

  it("is offered when the worktree exists and no session of the step is open", () => {
    expect(canContinue(inWorktree, undefined)).toBe(true);
  });

  it("is not offered without a worktree", () => {
    expect(canContinue(undefined, undefined)).toBe(false);
    expect(canContinue(branch("2o/login/step-1"), undefined)).toBe(false);
  });

  it("is not offered while a session of the step is open", () => {
    expect(canContinue(inWorktree, task(1, "waiting"))).toBe(false);
    expect(canContinue(inWorktree, task(1, "running"))).toBe(false);
  });
});
