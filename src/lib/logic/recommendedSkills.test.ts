import { describe, expect, it } from "vitest";
import raw from "../../../src-tauri/resources/agent-plugins.json";
import type { Provider } from "$lib/types";
import type { SkillInfo } from "$lib/types-skills";
import {
  findPluginSkill,
  isPluginInstalled,
  missingPluginCommands,
  sortRecommended,
} from "./recommendedSkills";
import type { AgentPlugin } from "./skillCommands";

const builtin = raw as AgentPlugin[];

const plugin = (overrides: Partial<AgentPlugin> = {}): AgentPlugin => ({
  id: "sample",
  name: "Sample",
  description: "Sample plugin.",
  homepage: "https://example.com",
  install: {},
  notes: "",
  ...overrides,
});

const skill = (
  name: string,
  providers: Provider[] = ["claude"],
): SkillInfo => ({
  name,
  description: "",
  source: null,
  providers,
  managed: false,
  path: `C:\\skills\\${name}`,
});

describe("sortRecommended", () => {
  it("puts understand-anything first without mutating input", () => {
    const input = [
      plugin({ id: "alpha" }),
      plugin({ id: "understand-anything" }),
      plugin({ id: "beta" }),
    ];
    expect(sortRecommended(input).map((p) => p.id)).toEqual([
      "understand-anything",
      "alpha",
      "beta",
    ]);
    expect(input.map((p) => p.id)).toEqual([
      "alpha",
      "understand-anything",
      "beta",
    ]);
  });
});

describe("isPluginInstalled", () => {
  it("matches the built-in Understand Anything entry by its skill field", () => {
    const ua = builtin.find((p) => p.id === "understand-anything")!;
    expect(ua.skill).toBe("understand");
    expect(isPluginInstalled(ua, [])).toBe(false);
    expect(isPluginInstalled(ua, [skill("understand-extra")])).toBe(false);
    expect(isPluginInstalled(ua, [skill("understand")])).toBe(true);
    expect(isPluginInstalled(ua, [skill("Understand")])).toBe(true);
  });

  it("returns false when plugin skill is unknown instead of guessing", () => {
    const unknown = plugin({ id: "understand", name: "understand" });
    const blank = plugin({ id: "x", skill: "   " });
    expect(isPluginInstalled(unknown, [skill("understand")])).toBe(false);
    expect(isPluginInstalled(blank, [skill("x")])).toBe(false);
    expect(findPluginSkill(unknown, [skill("understand")])).toBeUndefined();
  });
});

describe("missingPluginCommands", () => {
  const cmds: { provider: Provider; command: string }[] = [
    { provider: "claude", command: "c" },
    { provider: "antigravity", command: "a" },
  ];

  it("keeps all commands when not installed", () => {
    expect(missingPluginCommands(cmds, undefined)).toEqual(cmds);
  });

  it("keeps only providers that do not have the skill yet", () => {
    expect(
      missingPluginCommands(cmds, skill("understand", ["claude"])),
    ).toEqual([{ provider: "antigravity", command: "a" }]);
    expect(
      missingPluginCommands(
        cmds,
        skill("understand", ["claude", "antigravity"]),
      ),
    ).toEqual([]);
  });
});
