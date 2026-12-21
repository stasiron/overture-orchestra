import { describe, expect, it } from "vitest";
import type { AgentProfile } from "$lib/types";
import {
  agentSubtitle,
  effortFor,
  enabledAgents,
  parseLevels,
  pickInitialAgent,
  providerEnabled,
  toggleProvider,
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
  enabled: true,
  disabledEfforts: [],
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

describe("provider switches", () => {
  it("filters out agents whose provider is disabled", () => {
    const claude = { ...agent("claude", []), id: "claude-sonnet" };
    const agy = { ...agent("antigravity", []), id: "gemini-neon" };
    const codex = { ...agent("codex", []), id: "codex-default" };
    const cfg = {
      agents: [claude, agy, codex],
      disabledProviders: ["claude" as const],
    };
    expect(providerEnabled(cfg, "claude")).toBe(false);
    expect(providerEnabled(cfg, "antigravity")).toBe(true);
    expect(providerEnabled(null, "claude")).toBe(true);
    expect(enabledAgents(cfg).map((a) => a.id)).toEqual([
      "gemini-neon",
      "codex-default",
    ]);
    expect(enabledAgents(null)).toEqual([]);
  });

  it("toggles a provider on and off without duplicates", () => {
    expect(toggleProvider([], "claude", false)).toEqual(["claude"]);
    expect(toggleProvider(["claude"], "claude", false)).toEqual(["claude"]);
    expect(toggleProvider(["claude", "codex"], "claude", true)).toEqual([
      "codex",
    ]);
  });

  it("picks an enabled preset or falls back to the first enabled agent", () => {
    const a = { ...agent("antigravity", []), id: "gemini-neon" };
    expect(pickInitialAgent([a], null)).toBeNull();
    expect(pickInitialAgent([a], "claude-sonnet")).toBe("gemini-neon");
    expect(pickInitialAgent([a], "gemini-neon")).toBe("gemini-neon");
  });
});
