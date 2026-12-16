import { describe, expect, it } from "vitest";
import type { AgentProfile } from "$lib/types";
import { agentSubtitle, canContinue, canPickConversation } from "./agents";

const agent = (
  provider: AgentProfile["provider"],
  args: string[],
): AgentProfile => ({
  id: "a",
  label: "A",
  provider,
  command: "x",
  args,
  instructionsArgs: null,
  color: "#D97757",
  tier: "light",
});

describe("agentSubtitle", () => {
  it("shows program, model and effort", () => {
    const a = agent("claude", [
      "--model",
      "opus",
      "--effort",
      "high",
      "{prompt}",
    ]);
    expect(agentSubtitle(a)).toBe("Claude Code · opus · high");
  });
  it("skips missing or placeholder values", () => {
    expect(
      agentSubtitle(
        agent("antigravity", ["--effort", "medium", "-i", "{prompt}"]),
      ),
    ).toBe("Antigravity · medium");
    expect(agentSubtitle(agent("codex", ["--model"]))).toBe("Codex");
  });
});

describe("conversation abilities", () => {
  it("only Claude has its own picker", () => {
    expect(canPickConversation("claude")).toBe(true);
    expect(canPickConversation("antigravity")).toBe(false);
  });
  it("Claude and Antigravity can continue", () => {
    expect(canContinue("antigravity")).toBe(true);
    expect(canContinue(null)).toBe(false);
  });
});
