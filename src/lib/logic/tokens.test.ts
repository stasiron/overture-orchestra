import { describe, expect, it } from "vitest";
import type { TokenStats } from "$lib/types-history";
import {
  formatTokens,
  resolveModel,
  summarizeTokens,
  type AgentModelInfo,
} from "./tokens";

const AGENTS: AgentModelInfo[] = [
  { id: "claude-sonnet", model: "claude-sonnet-4-6", label: "Claude Sonnet" },
  { id: "gemini-neon", model: null, label: "Gemini Neon" },
];

const row = (over: Partial<TokenStats> = {}): TokenStats => ({
  projectId: "p1",
  model: "claude-opus-4-6",
  agentId: null,
  input: 0,
  output: 0,
  costUsd: null,
  conversations: 1,
  ...over,
});

describe("formatTokens", () => {
  it("formats small, thousand, million and billion counts compactly", () => {
    expect(formatTokens(0)).toBe("0");
    expect(formatTokens(950)).toBe("950");
    expect(formatTokens(1_000)).toBe("1k");
    expect(formatTokens(12_340)).toBe("12.3k");
    expect(formatTokens(999_950)).toBe("1M");
    expect(formatTokens(1_200_000)).toBe("1.2M");
    expect(formatTokens(2_500_000_000)).toBe("2.5B");
  });
});

describe("resolveModel", () => {
  it("prefers reported model and falls back to agent profile model, label, id or unknown", () => {
    expect(
      resolveModel(
        { model: "claude-opus-4-6", agentId: "claude-sonnet" },
        AGENTS,
      ),
    ).toBe("claude-opus-4-6");
    expect(
      resolveModel({ model: null, agentId: "claude-sonnet" }, AGENTS),
    ).toBe("claude-sonnet-4-6");
    expect(resolveModel({ model: null, agentId: "gemini-neon" }, AGENTS)).toBe(
      "Gemini Neon",
    );
    expect(resolveModel({ model: null, agentId: "custom-1" }, AGENTS)).toBe(
      "custom-1",
    );
    expect(resolveModel({ model: null, agentId: null }, AGENTS)).toBe(
      "unknown",
    );
  });
});

describe("summarizeTokens", () => {
  it("computes totals, model shares and project × model grouping with stable colors", () => {
    const res = summarizeTokens(
      [
        row({ projectId: "p1", model: "opus", input: 600, output: 150 }),
        row({
          projectId: "p1",
          model: null,
          agentId: "claude-sonnet",
          input: 200,
          output: 50,
        }),
        row({ projectId: "p2", model: "opus", input: 100, output: 100 }),
        row({ projectId: "p2", model: "haiku", input: 0, output: 0 }),
      ],
      AGENTS,
    );

    expect(res.total.total).toBe(1200);
    expect(res.total.input).toBe(900);
    expect(res.total.output).toBe(300);
    expect(res.total.models.map((m) => [m.model, m.pct, m.color])).toEqual([
      ["opus", 79, "var(--lane-0)"],
      ["claude-sonnet-4-6", 21, "var(--lane-1)"],
    ]);

    expect(res.projects.map((p) => p.projectId)).toEqual(["p1", "p2"]);
    expect(res.projects[0].total).toBe(1000);
    expect(
      res.projects[0].models.map((m) => [m.model, m.pct, m.color]),
    ).toEqual([
      ["opus", 75, "var(--lane-0)"],
      ["claude-sonnet-4-6", 25, "var(--lane-1)"],
    ]);
    expect(res.projects[1].total).toBe(200);
    expect(res.projects[1].models[0].color).toBe("var(--lane-0)");
  });

  it("merges rows that resolve to the same model and handles empty input", () => {
    const empty = summarizeTokens([], AGENTS);
    expect(empty.total.total).toBe(0);
    expect(empty.projects).toEqual([]);

    const merged = summarizeTokens(
      [
        row({ model: "claude-sonnet-4-6", input: 300, output: 100 }),
        row({ model: null, agentId: "claude-sonnet", input: 100, output: 50 }),
      ],
      AGENTS,
    );
    expect(merged.total.models).toHaveLength(1);
    expect(merged.total.models[0].total).toBe(550);
    expect(merged.total.models[0].pct).toBe(100);
  });
});
