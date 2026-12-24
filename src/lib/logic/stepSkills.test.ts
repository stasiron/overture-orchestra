import { describe, expect, it } from "vitest";
import type { PlanStep } from "$lib/types";
import type { EffectiveSkill } from "$lib/types-skills";
import { turnOff } from "./skillRules";
import {
  canEditStepSkills,
  disabledEditReason,
  editableWaveSteps,
  EMPTY_CHOICE,
  mergeWaveSkills,
  planWaveSaves,
  stepSkillsSummary,
} from "./stepSkills";

const mk = (id: string, p: Partial<EffectiveSkill> = {}): EffectiveSkill => ({
  id,
  kind: "skill",
  name: id.split("@")[0],
  description: "",
  providers: ["claude"],
  state: "default",
  level: null,
  levels: [],
  source: "default",
  enforced: true,
  listTokens: 20,
  ...p,
});
const pony = (p: Partial<EffectiveSkill> = {}) =>
  mk("ponytail@ponytail", {
    kind: "plugin",
    levels: ["off", "lite", "full", "ultra"],
    ...p,
  });
const lean = (p: Partial<EffectiveSkill> = {}) => mk("lean-build", p);
const step = (id: number): PlanStep =>
  ({ id, skills: [], modes: {} }) as unknown as PlanStep;

describe("step skills", () => {
  it("disables editing for running, waiting and done steps only", () => {
    for (const s of ["ready", "blocked", "merge-pending"] as const) {
      expect(canEditStepSkills(s)).toBe(true);
    }
    for (const s of ["running", "waiting", "done"] as const) {
      expect(canEditStepSkills(s)).toBe(false);
    }
    expect(disabledEditReason("done")).toBeTruthy();
    expect(disabledEditReason("running")).toBeTruthy();
    expect(disabledEditReason("ready")).toBeNull();
  });

  it("picks only editable steps from a wave", () => {
    const out = editableWaveSteps([step(1), step(2), step(3), step(4)], {
      1: "ready",
      2: "running",
      3: "done",
      4: "blocked",
    });
    expect(out.map((s) => s.id)).toEqual([1, 4]);
  });

  it("summarizes what a step gets and marks board overrides", () => {
    const items = [
      pony({ state: "on", level: "ultra", source: "board" }),
      lean({ state: "on", source: "plan" }),
      mk("teach", { state: "off", source: "all" }),
    ];
    expect(stepSkillsSummary(items, step(1), false)).toEqual({
      text: "ponytail: ultra · lean-build",
      changed: true,
    });
    expect(
      stepSkillsSummary([lean({ state: "off" })], step(1), false).text,
    ).toBe("No skills");
    expect(stepSkillsSummary([lean()], step(1), false).text).toBe("Default");
  });

  it("merges wave skills, flags Mixed and labels step-only skills", () => {
    const merged = mergeWaveSkills([
      {
        stepId: 1,
        items: [pony({ level: "ultra" }), lean({ state: "on" })],
        choice: { states: {}, modes: { "ponytail@ponytail": "ultra" } },
      },
      {
        stepId: 2,
        items: [pony({ level: "lite", enforced: false })],
        choice: { states: {}, modes: { "ponytail@ponytail": "lite" } },
      },
    ]);
    expect(merged.mixed.has("ponytail@ponytail")).toBe(true);
    expect(merged.currentLabels["ponytail@ponytail"]).toBe("Mixed");
    expect(merged.items[1].enforced).toBe(false);
    expect(merged.notes["lean-build"]).toBe("Applies to step #1");
    expect(merged.notes["ponytail@ponytail"]).toBeUndefined();
  });

  it("saves only dirty keys and preserves untouched per-step choices", () => {
    const [p, s, a] = [pony(), lean(), mk("agy-only", { enforced: false })];
    const e1 = {
      stepId: 1,
      items: [p, s],
      choice: { states: {}, modes: { "ponytail@ponytail": "ultra" } },
    };
    const e2 = {
      stepId: 2,
      items: [p, s, a],
      choice: { states: { "lean-build": "off" as const }, modes: {} },
    };
    const draft = {
      states: { "lean-build": "on" as const, "agy-only": "off" as const },
      modes: {},
    };
    const dirty = new Set(["lean-build", "agy-only"]);
    expect(planWaveSaves([e1, e2], draft, dirty)).toEqual([
      {
        steps: [1],
        choice: {
          states: { "lean-build": "on" },
          modes: { "ponytail@ponytail": "ultra" },
        },
      },
      {
        steps: [2],
        choice: {
          states: { "agy-only": "off", "lean-build": "on" },
          modes: {},
        },
      },
    ]);
    expect(planWaveSaves([e2], EMPTY_CHOICE, new Set(["lean-build"]))).toEqual([
      { steps: [2], choice: null },
    ]);
  });

  it("saves Plain agent as plugins switched off, not only their level", () => {
    const entry = {
      stepId: 1,
      items: [pony(), lean()],
      choice: { states: {}, modes: { "ponytail@ponytail": "ultra" } },
    };
    const draft = turnOff(entry.choice, entry.items);
    const dirty = new Set(entry.items.map((i) => i.id));
    expect(planWaveSaves([entry], draft, dirty)[0].choice).toEqual({
      states: { "lean-build": "off", "ponytail@ponytail": "off" },
      modes: {},
    });
  });
});
