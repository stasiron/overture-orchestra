import { describe, expect, it } from "vitest";
import type { PlanCost } from "$lib/types-history";
import { planLabel, sumUsd, usd } from "./cost";

const row = (over: Partial<PlanCost> = {}): PlanCost => ({
  kind: "plan",
  projectId: "p1",
  planId: "login",
  stepsUsd: null,
  orchestratorUsd: null,
  totalUsd: null,
  steps: 0,
  uncosted: 0,
  ...over,
});

describe("cost", () => {
  it("shows an unknown cost as a dash, not as zero", () => {
    expect(usd(null)).toBe("–");
    expect(usd(0)).toBe("$0.00");
    expect(sumUsd([])).toBeNull();
    expect(sumUsd([null, null])).toBeNull();
    expect(sumUsd([1.5, null, 2])).toBe(3.5);
  });

  it("names plan rows and the two other rows", () => {
    expect(planLabel(row(), null)).toBe("login");
    expect(planLabel(row(), "Shop")).toBe("Shop · login");
    expect(planLabel(row({ kind: "noPlan" }), null)).toBe(
      "Orchestrator without a plan",
    );
    expect(planLabel(row({ kind: "terminals" }), null)).toBe("Terminals");
  });
});
