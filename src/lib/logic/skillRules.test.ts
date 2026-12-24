import { describe, expect, it } from "vitest";
import type { EffectiveSkill, SkillRule } from "$lib/types-skills";
import {
  currentValue,
  filterByName,
  ownValue,
  scopeChoice,
  sessionTokens,
  setScopeChoice,
  turnOff,
  withValue,
} from "./skillRules";

const item = (p: Partial<EffectiveSkill> = {}): EffectiveSkill => ({
  id: "teach",
  kind: "skill",
  name: "teach",
  description: "",
  providers: ["claude"],
  state: "default",
  level: null,
  levels: [],
  source: "default",
  enforced: true,
  listTokens: 10,
  ...p,
});
const pony = item({
  id: "ponytail@ponytail",
  name: "ponytail",
  levels: ["off", "full", "ultra"],
});
const empty = { states: {}, modes: {} };

describe("skill rules", () => {
  it("sets and removes entries of one scope only", () => {
    const other: SkillRule = {
      projectId: null,
      agentId: null,
      states: { teach: "on" },
      modes: {},
    };
    const rules = setScopeChoice(
      [other],
      "p",
      null,
      withValue(empty, item(), "off"),
    );
    expect(scopeChoice(rules, "p", null).states).toEqual({ teach: "off" });
    expect(scopeChoice(rules, null, null).states).toEqual({ teach: "on" });
    const back = withValue(scopeChoice(rules, "p", null), item(), "default");
    expect(setScopeChoice(rules, "p", null, back)).toEqual([other]);
  });

  it("stores a level for plugins with levels", () => {
    const off = turnOff(empty, [pony]);
    expect(off.states).toEqual({ [pony.id]: "off" });
    expect(ownValue(pony, off)).toBe("off");
    const ultra = withValue(off, pony, "ultra");
    expect(ultra).toEqual({ states: {}, modes: { [pony.id]: "ultra" } });
    expect(ownValue(pony, ultra)).toBe("ultra");
    expect(turnOff(ultra, [pony]).modes).toEqual({});
  });

  it("filters by name", () => {
    expect(filterByName([item(), pony], " PONY ")).toEqual([pony]);
    expect(filterByName([item(), pony], "")).toHaveLength(2);
  });

  it("sums only Claude items that are not off", () => {
    const items = [
      item(),
      item({ state: "on" }),
      item({ state: "off" }),
      item({ enforced: false, providers: ["antigravity"] }),
    ];
    expect(sessionTokens(items)).toBe(20);
    expect(sessionTokens([item({ enforced: false })])).toBeNull();
  });

  it("says where a value comes from", () => {
    expect(currentValue(item())).toBe("default");
    expect(currentValue(item({ state: "off" }))).toBe("off, built-in default");
    expect(currentValue(item({ level: "ultra", source: "all" }))).toBe(
      "ultra, from All projects",
    );
  });
});
