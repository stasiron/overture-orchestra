import { expect, it } from "vitest";
import type { AgentProfile } from "$lib/types";
import { agentPrograms } from "./programs";

const agent = (command: string, over: Partial<AgentProfile> = {}) =>
  ({ command, provider: "custom", enabled: true, ...over }) as AgentProfile;

it("lists each program of the enabled agents once", () => {
  const agents = [
    agent("claude", { provider: "claude" }),
    agent("claude", { provider: "claude" }),
    agent("agy", { provider: "antigravity" }),
    agent("off", { enabled: false }),
    agent("future-agent"),
    agent(""),
  ];
  expect(agentPrograms({ agents, disabledProviders: [] })).toEqual([
    "claude",
    "agy",
    "future-agent",
  ]);
  expect(agentPrograms({ agents, disabledProviders: ["antigravity"] })).toEqual(
    ["claude", "future-agent"],
  );
  expect(agentPrograms(null)).toEqual([]);
});
