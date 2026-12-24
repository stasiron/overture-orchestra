import { describe, expect, it } from "vitest";
import type { TokenStats } from "$lib/types-history";
import type { AgentModelInfo } from "./tokens";
import { byModel } from "./tokensByModel";

const AGENTS: AgentModelInfo[] = [
  { id: "claude-opus", model: "claude-opus-4-6", label: "Claude Opus" },
  { id: "claude-sonnet", model: "claude-sonnet-4-6", label: "Claude Sonnet" },
  { id: "gemini-neon", model: null, label: "Gemini Neon" },
];

const stat = (over: Partial<TokenStats> = {}): TokenStats => ({
  projectId: "p1",
  model: "claude-opus-4-6",
  agentId: null,
  input: 0,
  output: 0,
  costUsd: null,
  conversations: 1,
  ...over,
});

describe("byModel", () => {
  it("merges rows by model across projects, sums tokens and conversations, and sorts by total descending", () => {
    const rows = byModel(
      [
        stat({
          projectId: "p1",
          model: "claude-sonnet-4-6",
          input: 200,
          output: 100,
          conversations: 2,
        }),
        stat({
          projectId: "p2",
          model: "claude-opus-4-6",
          input: 500,
          output: 200,
          conversations: 3,
        }),
        stat({
          projectId: "p1",
          model: "claude-opus-4-6",
          input: 100,
          output: 50,
          conversations: 1,
        }),
        stat({
          projectId: "p2",
          model: null,
          agentId: "claude-sonnet",
          input: 50,
          output: 50,
          conversations: 1,
        }),
      ],
      AGENTS,
    );

    expect(rows).toEqual([
      {
        model: "claude-opus-4-6",
        label: "Claude Opus",
        input: 600,
        output: 250,
        total: 850,
        share: 68,
        costUsd: null,
        conversations: 4,
        color: "var(--lane-0)",
      },
      {
        model: "claude-sonnet-4-6",
        label: "Claude Sonnet",
        input: 250,
        output: 150,
        total: 400,
        share: 32,
        costUsd: null,
        conversations: 3,
        color: "var(--lane-1)",
      },
    ]);
  });

  it("falls back to profile model/label and unknown when model is missing", () => {
    const rows = byModel(
      [
        stat({
          model: null,
          agentId: "gemini-neon",
          input: 300,
          output: 100,
          conversations: 2,
        }),
        stat({
          model: null,
          agentId: null,
          input: 100,
          output: 0,
          conversations: 1,
        }),
        stat({
          model: "qwen2.5-coder:7b",
          agentId: null,
          input: 400,
          output: 100,
          conversations: 1,
        }),
      ],
      AGENTS,
    );

    expect(rows.map((r) => [r.model, r.label, r.total, r.share])).toEqual([
      ["qwen2.5-coder:7b", "qwen2.5-coder:7b", 500, 50],
      ["Gemini Neon", "Gemini Neon", 400, 40],
      ["unknown", "unknown", 100, 10],
    ]);
  });

  it("lists Claude Code models first with their cost and no tokens", () => {
    const claude = { input: null, output: null };
    const rows = byModel(
      [
        stat({ model: "gemini-pro", input: 300, output: 100 }),
        stat({ ...claude, costUsd: 1.5 }),
        stat({ ...claude, projectId: "p2", costUsd: 2 }),
        stat({ ...claude, model: "claude-sonnet-4-6" }),
      ],
      AGENTS,
    );

    expect(rows.map((r) => [r.model, r.total, r.costUsd])).toEqual([
      ["claude-opus-4-6", null, 3.5],
      ["claude-sonnet-4-6", null, null],
      ["gemini-pro", 400, null],
    ]);
  });

  it("ignores zero-token rows and handles empty input", () => {
    expect(byModel([], AGENTS)).toEqual([]);
    expect(
      byModel(
        [stat({ model: "claude-opus-4-6", input: 0, output: 0 })],
        AGENTS,
      ),
    ).toEqual([]);
  });
});
