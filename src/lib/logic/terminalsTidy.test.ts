import { describe, expect, it } from "vitest";
import { plan, step, task } from "./fixtures.test-helpers";
import {
  addHidden,
  hiddenSessions,
  idleToHide,
  mergedTaskSessions,
  removeHidden,
  scopedSessions,
  shouldUnhide,
  visibleSessions,
} from "./terminalsTidy";

describe("idleToHide / visibleSessions / hiddenSessions", () => {
  const s1 = task(1, "running");
  const s2 = task(2, "waiting");
  const s3 = task(3, "exited");

  it("hides waiting and exited sessions, keeping running ones", () => {
    expect(idleToHide([s1, s2, s3], new Set())).toEqual(["s2", "s3"]);
  });

  it("skips sessions that are already hidden", () => {
    const hidden = new Set(["s2"]);
    expect(idleToHide([s1, s2, s3], hidden)).toEqual(["s3"]);
    expect(visibleSessions([s1, s2, s3], hidden).map((s) => s.id)).toEqual([
      "s1",
      "s3",
    ]);
    expect(hiddenSessions([s1, s2, s3], hidden).map((s) => s.id)).toEqual([
      "s2",
    ]);
  });

  it("unhides only when status becomes running", () => {
    expect(shouldUnhide(s1)).toBe(true);
    expect(shouldUnhide(s2)).toBe(false);
    expect(shouldUnhide(s3)).toBe(false);
  });

  it("adds and removes hidden ids without mutating the original set", () => {
    const base = new Set(["s2"]);
    expect(addHidden(base, ["s2"])).toBe(base);
    const added = addHidden(base, ["s3"]);
    expect([...added]).toEqual(["s2", "s3"]);
    expect([...base]).toEqual(["s2"]);
    expect(removeHidden(base, ["s9"])).toBe(base);
    expect([...removeHidden(added, ["s2"])]).toEqual(["s3"]);
  });
});

describe("docked sessions", () => {
  it("are left out of the project's and of all terminals", () => {
    const mine = task(1, "waiting");
    const git = task(2, "waiting");
    const other = { ...task(3, "running"), projectId: "p2" };
    const shown = visibleSessions([mine, git, other], new Set(["s2"]));
    const ids = (scope: "project" | "all") =>
      scopedSessions(shown, scope, "p1").map((s) => s.id);
    expect(ids("project")).toEqual(["s1"]);
    expect(ids("all")).toEqual(["s1", "s3"]);
  });
});

describe("mergedTaskSessions", () => {
  it("selects only task sessions whose step is done in the main plan", () => {
    const p = plan([
      step(1, { done: true }),
      step(2, { done: false, doneInBranch: true }),
      step(3, { done: false }),
    ]);
    const merged = task(1, "waiting");
    const branchOnly = task(2, "waiting");
    const pending = task(3, "running");
    const orch = {
      ...task(1, "waiting"),
      id: "o1",
      kind: "orchestrator" as const,
    };
    const manual = { ...task(1, "exited"), id: "m1", kind: "manual" as const };
    const otherProj = { ...task(1, "waiting"), id: "x1", projectId: "p2" };

    const res = mergedTaskSessions(
      [merged, branchOnly, pending, orch, manual, otherProj],
      [p],
      "p1",
    );
    expect(res.map((s) => s.id)).toEqual(["s1"]);
  });

  it("returns empty when no plan matches", () => {
    expect(mergedTaskSessions([task(1, "waiting")], [], "p1")).toEqual([]);
  });
});
