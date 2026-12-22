import { describe, expect, it } from "vitest";
import type { AgentProfile } from "$lib/types";
import {
  activeDefault,
  activeEfforts,
  agentSubtitle,
  effortFor,
  enabledAgents,
  toggleEffort,
} from "./agents";

const leveled = (
  defaultEffort: string | null,
  disabledEfforts: string[] = [],
  enabled = true,
): AgentProfile => ({
  id: "claude-opus",
  label: "Claude Opus",
  provider: "claude",
  command: "claude",
  args: ["{prompt}"],
  instructionsArgs: null,
  color: "#D97757",
  model: "opus",
  efforts: ["low", "medium", "high", "max"],
  defaultEffort,
  useFor: "",
  enabled,
  disabledEfforts,
});

describe("activeEfforts", () => {
  it("skips switched-off and unknown levels while keeping order", () => {
    expect(activeEfforts(leveled("high", ["medium", "nope"]))).toEqual([
      "low",
      "high",
      "max",
    ]);
  });
});

describe("activeDefault", () => {
  it("falls back to nearest lower level, then higher", () => {
    const pick = (off: string[]) => activeDefault(leveled("high", off));
    expect(pick([])).toBe("high");
    expect(pick(["high"])).toBe("medium");
    expect(pick(["high", "medium"])).toBe("low");
    expect(pick(["high", "medium", "low"])).toBe("max");
    expect(pick(["low", "medium", "high", "max"])).toBeNull();
    expect(activeDefault(leveled(null))).toBeNull();
    expect(activeDefault(leveled("unknown"))).toBeNull();
  });
});

describe("effortFor and agentSubtitle with disabled levels", () => {
  it("rejects disabled chosen levels and falls back to active default", () => {
    const a = leveled("high", ["high", "max"]);
    expect(effortFor(a, "max")).toBe("medium");
    expect(effortFor(a, "low")).toBe("low");
    expect(effortFor(a, null)).toBe("medium");
    expect(agentSubtitle(a)).toBe("Claude Code · opus · medium");
  });

  it("returns null when all levels are disabled", () => {
    const a = leveled("high", ["low", "medium", "high", "max"]);
    expect(effortFor(a, "high")).toBeNull();
  });
});

describe("enabledAgents with per-agent switch", () => {
  it("excludes agents with enabled = false", () => {
    const on = leveled("high", [], true);
    const off = { ...leveled("high", [], false), id: "claude-sonnet" };
    const cfg = { agents: [on, off], disabledProviders: [] };
    expect(enabledAgents(cfg).map((a) => a.id)).toEqual(["claude-opus"]);
  });
});

describe("toggleEffort", () => {
  const levels = ["low", "medium", "high"];

  it("turns an enabled level off and a disabled level back on", () => {
    expect(toggleEffort(levels, [], "high")).toEqual(["high"]);
    expect(toggleEffort(levels, ["high"], "high")).toEqual([]);
  });

  it("refuses to turn off the last enabled level", () => {
    expect(toggleEffort(levels, ["low", "high"], "medium")).toEqual([
      "low",
      "high",
    ]);
  });
});
