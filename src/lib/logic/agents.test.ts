import { describe, expect, it } from "vitest";
import type { AgentProfile } from "$lib/types";
import {
  agentSubtitle,
  effortFor,
  parseLevels,
  canContinue,
  canPickConversation,
  conversationModes,
  toConversation,
} from "./agents";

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
  model: null,
  efforts: [],
  defaultEffort: null,
  useFor: "",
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

describe("levels", () => {
  it("parses a level list", () => {
    expect(parseLevels(" low, medium  high,low ")).toEqual([
      "low",
      "medium",
      "high",
    ]);
  });
  it("picks the chosen level or the default", () => {
    const a = {
      ...agent("claude", ["{prompt}"]),
      model: "sonnet",
      efforts: ["low", "high"],
      defaultEffort: "low",
    };
    expect(effortFor(a, "high")).toBe("high");
    expect(effortFor(a, "max")).toBe("low");
    expect(effortFor(agent("codex", []), "high")).toBeNull();
    expect(agentSubtitle(a, "high")).toBe("Claude Code · sonnet · high");
    expect(agentSubtitle(a)).toBe("Claude Code · sonnet · low");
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

describe("conversationModes", () => {
  it("offers what each program supports", () => {
    expect(conversationModes("claude")).toEqual([
      "new",
      "continue",
      "pick",
      "resume",
    ]);
    expect(conversationModes("antigravity")).toEqual(["new", "continue"]);
    expect(conversationModes(null)).toEqual(["new"]);
  });
});

describe("toConversation", () => {
  it("needs an id to resume", () => {
    expect(toConversation("resume", null)).toBeNull();
    expect(toConversation("resume", "c1")).toEqual({
      mode: "resume",
      id: "c1",
    });
    expect(toConversation("pick", "c1")).toEqual({ mode: "pick" });
  });
});
