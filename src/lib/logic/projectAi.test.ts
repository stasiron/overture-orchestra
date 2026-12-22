import { describe, expect, it } from "vitest";
import type { AgentProfile } from "$lib/types";
import {
  defaultView,
  projectTabs,
  visibleAgents,
  visibleView,
} from "./projectAi";

const agent = (id: string): AgentProfile => ({
  id,
  label: id,
  provider: "claude",
  command: "claude",
  args: [],
  instructionsArgs: null,
  color: "#E4572E",
  model: null,
  efforts: [],
  defaultEffort: null,
  useFor: "",
  enabled: true,
  disabledEfforts: [],
});

describe("projectTabs", () => {
  it("shows all tabs when AI is visible", () => {
    expect(projectTabs(false)).toEqual([
      "board",
      "terminals",
      "git",
      "map",
      "checks",
      "deploy",
      "history",
    ]);
  });

  it("hides Board and History when AI is hidden", () => {
    expect(projectTabs(true)).toEqual([
      "terminals",
      "git",
      "map",
      "checks",
      "deploy",
    ]);
  });
});

describe("defaultView", () => {
  it("uses Board normally and Git when AI is hidden", () => {
    expect(defaultView(false)).toBe("board");
    expect(defaultView(true)).toBe("git");
  });
});

describe("visibleView", () => {
  it("keeps any tab when AI is visible", () => {
    expect(visibleView("board", false)).toBe("board");
    expect(visibleView("history", false)).toBe("history");
    expect(visibleView("git", false)).toBe("git");
  });

  it("falls back to Git for hidden tabs", () => {
    expect(visibleView("board", true)).toBe("git");
    expect(visibleView("history", true)).toBe("git");
  });

  it("keeps remaining tabs when AI is hidden", () => {
    expect(visibleView("terminals", true)).toBe("terminals");
    expect(visibleView("git", true)).toBe("git");
    expect(visibleView("map", true)).toBe("map");
    expect(visibleView("checks", true)).toBe("checks");
    expect(visibleView("deploy", true)).toBe("deploy");
  });
});

describe("visibleAgents", () => {
  const agents = [agent("claude"), agent("agy")];

  it("returns all agents when AI is visible or project is missing", () => {
    expect(visibleAgents({ hideAi: false }, agents)).toEqual(agents);
    expect(visibleAgents(null, agents)).toEqual(agents);
    expect(visibleAgents(undefined, agents)).toEqual(agents);
  });

  it("hides agents when hideAi is true unless allowAgents is set", () => {
    expect(visibleAgents({ hideAi: true }, agents)).toEqual([]);
    expect(visibleAgents({ hideAi: true }, agents, false)).toEqual([]);
    expect(visibleAgents({ hideAi: true }, agents, true)).toEqual(agents);
  });
});
