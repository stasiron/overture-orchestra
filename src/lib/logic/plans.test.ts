import { describe, expect, it } from "vitest";
import { plan } from "./fixtures.test-helpers";
import { needsAgyTrustPrompt, planRepoLabel, sortPlans } from "./plans";

const p = (id: string, status: string, modifiedMs: number) => ({
  ...plan([]),
  id,
  status,
  modifiedMs,
});

describe("sortPlans", () => {
  it("puts plans to work on first, newest first inside a status", () => {
    const sorted = sortPlans([
      p("root", "draft", 30),
      p("ci", "draft", 20),
      p("main", "ready", 10),
      p("old", "done", 40),
      p("now", "in_progress", 5),
    ]);
    expect(sorted.map((x) => x.id)).toEqual([
      "now",
      "main",
      "root",
      "ci",
      "old",
    ]);
  });
});

describe("planRepoLabel", () => {
  it("names the submodule or the project", () => {
    expect(planRepoLabel({ ...plan([]), repo: "party-games" })).toBe(
      "party-games",
    );
    expect(planRepoLabel(plan([]))).toBe("project");
  });
});

describe("needsAgyTrustPrompt", () => {
  const agents = [
    { id: "gemini-neon", provider: "antigravity" as const },
    { id: "claude-sonnet", provider: "claude" as const },
  ];

  it("asks only for undecided projects running an Antigravity step", () => {
    expect(
      needsAgyTrustPrompt(
        { trustAgyWorktrees: null },
        { agentId: "gemini-neon" },
        agents,
      ),
    ).toBe(true);
    expect(
      needsAgyTrustPrompt(
        { trustAgyWorktrees: true },
        { agentId: "gemini-neon" },
        agents,
      ),
    ).toBe(false);
    expect(
      needsAgyTrustPrompt(
        { trustAgyWorktrees: false },
        { agentId: "gemini-neon" },
        agents,
      ),
    ).toBe(false);
    expect(
      needsAgyTrustPrompt(
        { trustAgyWorktrees: null },
        { agentId: "claude-sonnet" },
        agents,
      ),
    ).toBe(false);
    expect(needsAgyTrustPrompt(null, { agentId: "gemini-neon" }, agents)).toBe(
      false,
    );
    expect(needsAgyTrustPrompt({ trustAgyWorktrees: null }, null, agents)).toBe(
      false,
    );
  });
});
