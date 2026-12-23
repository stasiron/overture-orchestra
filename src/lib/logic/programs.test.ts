import { describe, expect, it } from "vitest";
import type { AgentProfile } from "$lib/types";
import {
  PROGRAMS,
  agentPrograms,
  installProgram,
  installedPlugin,
  neededPrograms,
  updateAll,
} from "./programs";

const agent = (command: string, over: Partial<AgentProfile> = {}) =>
  ({ command, provider: "custom", enabled: true, ...over }) as AgentProfile;

const agents = [
  agent("claude", { provider: "claude" }),
  agent("claude", { provider: "claude" }),
  agent("agy", { provider: "antigravity" }),
  agent("off", { enabled: false }),
  agent("future-agent"),
  agent(""),
];

describe("needed programs", () => {
  it("lists each program of the enabled agents once", () => {
    expect(agentPrograms({ agents, disabledProviders: [] })).toEqual([
      "claude",
      "agy",
      "future-agent",
    ]);
    expect(
      agentPrograms({ agents, disabledProviders: ["antigravity"] }),
    ).toEqual(["claude", "future-agent"]);
    expect(agentPrograms(null)).toEqual([]);
  });

  it("always needs Git and Node.js", () => {
    expect(neededPrograms(null)).toEqual(["git", "node"]);
  });
});

describe("commands", () => {
  it("installs by exact winget id and never accepts for the human", () => {
    for (const p of PROGRAMS)
      expect(installProgram(p)).toMatch(/^winget install --id [\w.]+ -e$/);
  });

  it("updates only what has a newer version and known plugins", () => {
    const installed = ["ponytail@ponytail", "other@x"];
    const git = { id: "Git.Git", version: "3" };
    expect(updateAll([git], ["ponytail", "caveman"], installed)).toBe(
      "winget upgrade --id Git.Git -e; " +
        "claude plugin marketplace update ponytail; claude plugin update ponytail@ponytail",
    );
    expect(updateAll([], ["caveman"], installed)).toBe("");
  });

  it("refuses plugin ids that could carry a command", () => {
    expect(installedPlugin("ponytail", ["ponytail@x; calc"])).toBeUndefined();
    expect(installedPlugin("ponytail", ["ponytail-x@a"])).toBeUndefined();
  });
});
