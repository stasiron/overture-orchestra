import { describe, expect, it } from "vitest";
import type { RepoSnapshot } from "$lib/types";
import { deriveStates } from "./board";
import { plan, step, task } from "./fixtures.test-helpers";
import { branch } from "./git.test-helpers";
import {
  branchNote,
  mergePrompt,
  readyToMerge,
  stepBranches,
} from "./stepBranch";

const link = (n: number) => ({
  planId: "login",
  step: n,
  stepTitle: null,
  done: false,
});

describe("step branches", () => {
  const done = branch("2o/login/step-1", { aheadBase: 2, task: link(1) });
  const dirty = branch("2o/login/step-2", {
    aheadBase: 1,
    uncommitted: 3,
    task: link(2),
  });
  const snap = {
    repo: "",
    branches: [done, dirty, branch("2o/other/step-1", { aheadBase: 1 })],
  } as unknown as RepoSnapshot;

  it("finds each step's branch", () => {
    const p = plan([step(1), step(2)]);
    expect(Object.keys(stepBranches(p, [snap]))).toEqual(["1", "2"]);
  });

  it("is ready to merge only when the agent stopped and everything is committed", () => {
    expect(readyToMerge(done, undefined)).toBe(true);
    expect(readyToMerge(done, task(1, "waiting"))).toBe(true);
    expect(readyToMerge(done, task(1, "running"))).toBe(false);
    expect(readyToMerge(dirty, undefined)).toBe(false);
    expect(readyToMerge(branch("b", { task: link(1) }), undefined)).toBe(false);
    const clash = { ...done, conflict: { state: "conflicts", files: [] } };
    expect(readyToMerge(clash as typeof done, undefined)).toBe(false);
    expect(readyToMerge({ ...done, mergedIntoBase: true }, undefined)).toBe(
      false,
    );
  });

  it("marks finished steps to merge on the board and explains the others", () => {
    const p = plan([step(1), step(2)]);
    const states = deriveStates(
      p,
      [task(1, "waiting")],
      stepBranches(p, [snap]),
    );
    expect(states).toEqual({ 1: "merge-pending", 2: "ready" });
    expect(branchNote(dirty, undefined)).toBe(
      "3 uncommitted files: ask the agent to commit",
    );
    expect(branchNote(dirty, task(2, "running"))).toBeNull();
    expect(branchNote(done, undefined)).toBeNull();
  });

  it("asks the orchestrator to merge the listed step branches", () => {
    const p = plan([step(1), step(3)]);
    const text = mergePrompt(p, [1, 3], stepBranches(p, [snap]));
    expect(text).toContain("#1 (`2o/login/step-1`), #3 (`2o/login/step-3`)");
    expect(text).toContain("scal do `main`");
    expect(text).not.toContain("\n");
  });

  it("does not count a done step whose branch is not merged", () => {
    const p = plan([step(1, { done: true }), step(2, { dependsOn: [1] })]);
    const b = { ...done, task: { ...link(1), done: true } };
    const snap1 = { repo: "", branches: [b] } as unknown as RepoSnapshot;
    const states = deriveStates(p, [], stepBranches(p, [snap1]));
    expect(states).toEqual({ 1: "merge-pending", 2: "blocked" });
    expect(branchNote(b, undefined)).toBe(
      "Marked done, but its branch is not merged",
    );
    const mergedSnap = {
      repo: "",
      branches: [{ ...b, mergedIntoBase: true }],
    } as unknown as RepoSnapshot;
    expect(deriveStates(p, [], stepBranches(p, [mergedSnap]))).toEqual({
      1: "done",
      2: "ready",
    });
  });
});
