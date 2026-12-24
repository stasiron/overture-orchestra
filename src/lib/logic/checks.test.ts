import { describe, expect, it } from "vitest";
import type { CheckMark } from "$lib/types-checks";
import type { Plan, PlanCheck } from "$lib/types-plans";
import { checkKey, openChecksCount, planChecks } from "./checks";

function makePlan(id: string, checks: PlanCheck[]): Plan {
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
    modifiedMs: 0,
  };
}

function makeMark(
  text: string,
  done: boolean,
  note = "",
  atMs = 1000,
): CheckMark {
  return { text, done, note, atMs };
}

describe("checks logic", () => {
  it("builds storage key from planId and checkId", () => {
    expect(checkKey("alpha", "c1")).toBe("alpha|c1");
    expect(checkKey("sub/beta", "s1-2")).toBe("sub/beta|s1-2");
  });

  it("skips plans without checks", () => {
    const plans = [
      makePlan("empty", []),
      makePlan("with-checks", [
        { id: "c1", text: "Open tab", expect: "Tab opens", group: "" },
      ]),
    ];
    const result = planChecks(plans, {});
    expect(result.map((p) => p.planId)).toEqual(["with-checks"]);
    expect(result[0].done).toBe(0);
    expect(result[0].total).toBe(1);
  });

  it("counts done only when mark.text matches check.text, else marks changed", () => {
    const plans = [
      makePlan("p1", [
        { id: "c1", text: "Click Save", expect: "Saved", group: "UI" },
        { id: "c2", text: "Click Reload v2", expect: "Reloads", group: "UI" },
        { id: "c3", text: "Close window", expect: "Hides", group: "UI" },
      ]),
    ];
    const marks: Record<string, CheckMark> = {
      "p1|c1": makeMark("Click Save", true),
      "p1|c2": makeMark("Click Reload v1", true, "old note"),
      "p1|c3": makeMark("Close window", false, "stays open"),
    };

    const [p1] = planChecks(plans, marks);
    expect(p1.done).toBe(1);
    expect(p1.total).toBe(3);

    const [c1, c2, c3] = p1.groups[0].items;
    expect(c1).toMatchObject({ done: true, changed: false, note: "" });
    expect(c2).toMatchObject({ done: false, changed: true, note: "old note" });
    expect(c3).toMatchObject({
      done: false,
      changed: false,
      note: "stays open",
    });
    expect(openChecksCount(plans, marks)).toBe(2);
  });

  it("groups checks by group name in first-seen order", () => {
    const plans = [
      makePlan("p1", [
        { id: "a", text: "A", expect: "", group: "Stage 2" },
        { id: "b", text: "B", expect: "", group: "" },
        { id: "c", text: "C", expect: "", group: "Stage 2" },
        { id: "d", text: "D", expect: "", group: "Stage 1" },
      ]),
    ];
    const [p1] = planChecks(plans, {});
    expect(p1.groups.map((g) => g.name)).toEqual(["Stage 2", "", "Stage 1"]);
    expect(p1.groups[0].items.map((i) => i.check.id)).toEqual(["a", "c"]);
    expect(p1.groups[1].items.map((i) => i.check.id)).toEqual(["b"]);
    expect(p1.groups[2].items.map((i) => i.check.id)).toEqual(["d"]);
  });

  it("counts open checks across multiple plans", () => {
    const plans = [
      makePlan("p1", [
        { id: "1", text: "One", expect: "", group: "" },
        { id: "2", text: "Two", expect: "", group: "" },
      ]),
      makePlan("p2", [{ id: "1", text: "Three", expect: "", group: "" }]),
    ];
    const marks: Record<string, CheckMark> = {
      "p1|1": makeMark("One", true),
      "p2|1": makeMark("Three", true),
    };
    expect(openChecksCount(plans, marks)).toBe(1);
  });
});
