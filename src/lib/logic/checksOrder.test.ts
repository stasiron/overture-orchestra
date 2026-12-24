import { describe, expect, it } from "vitest";
import type { CheckMark } from "$lib/types-checks";
import type { Plan, PlanCheck } from "$lib/types-plans";
import { orderPlanChecks } from "./checksOrder";

function makePlan(id: string, modifiedMs: number, checks: PlanCheck[]): Plan {
  return {
    id,
    slug: id,
    repo: "",
    file: `.tasks/${id}.plan.json`,
    title: `Plan ${id}`,
    status: "ready",
    targetBranch: null,
    goal: "",
    notes: "",
    steps: [],
    checks,
    markers: [],
    errors: [],
    warnings: [],
    modifiedMs,
  };
}

function makeMark(text: string, done: boolean): CheckMark {
  return { text, done, note: "", atMs: 1000 };
}

describe("orderPlanChecks", () => {
  it("orders plans by modifiedMs according to newest/oldest without mutating input", () => {
    const plans = [
      makePlan("mid", 200, [{ id: "1", text: "M", expect: "", group: "" }]),
      makePlan("old", 100, [{ id: "1", text: "O", expect: "", group: "" }]),
      makePlan("new", 300, [{ id: "1", text: "N", expect: "", group: "" }]),
    ];

    expect(
      orderPlanChecks(plans, {}, "newest", false).map((p) => p.planId),
    ).toEqual(["new", "mid", "old"]);
    expect(
      orderPlanChecks(plans, {}, "oldest", false).map((p) => p.planId),
    ).toEqual(["old", "mid", "new"]);
    expect(plans.map((p) => p.id)).toEqual(["mid", "old", "new"]);
  });

  it("keeps file group order for oldest and reverses groups for newest while keeping item order", () => {
    const plans = [
      makePlan("p1", 100, [
        { id: "a1", text: "A1", expect: "", group: "Stage 1b" },
        { id: "a2", text: "A2", expect: "", group: "Stage 1b" },
        { id: "b1", text: "B1", expect: "", group: "Stage 2" },
        { id: "c1", text: "C1", expect: "", group: "Stage 7" },
      ]),
    ];

    const [oldest] = orderPlanChecks(plans, {}, "oldest", false);
    expect(oldest.groups.map((g) => g.name)).toEqual([
      "Stage 1b",
      "Stage 2",
      "Stage 7",
    ]);
    expect(oldest.groups[0].items.map((i) => i.check.id)).toEqual(["a1", "a2"]);

    const [newest] = orderPlanChecks(plans, {}, "newest", false);
    expect(newest.groups.map((g) => g.name)).toEqual([
      "Stage 7",
      "Stage 2",
      "Stage 1b",
    ]);
    expect(newest.groups[2].items.map((i) => i.check.id)).toEqual(["a1", "a2"]);
  });

  it("hides validly done checks, empty groups, and empty plans when openOnly is true", () => {
    const plans = [
      makePlan("all-done", 200, [
        { id: "1", text: "Done check", expect: "", group: "G1" },
      ]),
      makePlan("mixed", 100, [
        { id: "1", text: "Done in G1", expect: "", group: "G1" },
        { id: "2", text: "Open in G2", expect: "", group: "G2" },
        { id: "3", text: "Done in G2", expect: "", group: "G2" },
        { id: "4", text: "Changed text v2", expect: "", group: "G2" },
      ]),
    ];
    const marks: Record<string, CheckMark> = {
      "all-done|1": makeMark("Done check", true),
      "mixed|1": makeMark("Done in G1", true),
      "mixed|3": makeMark("Done in G2", true),
      // Changed check text invalidates the mark, so it stays open.
      "mixed|4": makeMark("Changed text v1", true),
    };

    const open = orderPlanChecks(plans, marks, "newest", true);
    expect(open.map((p) => p.planId)).toEqual(["mixed"]);
    expect(open[0].done).toBe(2);
    expect(open[0].total).toBe(4);
    expect(open[0].groups.map((g) => g.name)).toEqual(["G2"]);
    expect(open[0].groups[0].items.map((i) => i.check.id)).toEqual(["2", "4"]);

    const all = orderPlanChecks(plans, marks, "newest", false);
    expect(all.map((p) => p.planId)).toEqual(["all-done", "mixed"]);
    expect(all[1].groups.map((g) => g.name)).toEqual(["G2", "G1"]);
  });

  it("returns empty array when all checks are done and openOnly is true", () => {
    const plans = [
      makePlan("p1", 100, [{ id: "1", text: "One", expect: "", group: "" }]),
    ];
    const marks: Record<string, CheckMark> = {
      "p1|1": makeMark("One", true),
    };
    expect(orderPlanChecks(plans, marks, "newest", true)).toEqual([]);
  });
});
