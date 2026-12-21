import { describe, expect, it } from "vitest";
import raw from "../../../src-tauri/resources/agent-plugins.json";
import type { Provider } from "$lib/types";
import { BAD_PLUGIN, pluginCommands, type AgentPlugin } from "./skillCommands";
import { ATTACKS } from "./skillCommands.test-helpers";

const plugins = raw as AgentPlugin[];
const all: Provider[] = ["claude", "antigravity", "codex"];

describe("pluginCommands", () => {
  it("accepts every built-in plugin for both providers", () => {
    expect(plugins.map((p) => p.id)).toContain("understand-anything");
    for (const plugin of plugins) {
      const result = pluginCommands(plugin, all);
      expect(result.ok && result.commands.map((c) => c.provider)).toEqual(
        Object.keys(plugin.install),
      );
      expect(plugin.homepage).toMatch(/^https:\/\//);
      expect(JSON.stringify(result)).not.toMatch(
        /(\s-y\b|--bypass-audit|DISABLE_TELEMETRY)/,
      );
    }
  });

  it("returns only the given providers", () => {
    expect(pluginCommands(plugins[0], ["antigravity", "codex"])).toEqual({
      ok: true,
      commands: [
        { provider: "antigravity", command: plugins[0].install.antigravity },
      ],
    });
  });

  it("refuses a command with anything added", () => {
    for (const extra of [...ATTACKS, " -y"]) {
      for (const provider of ["claude", "antigravity"] as const) {
        const install = {
          [provider]: `${plugins[0].install[provider]}${extra}`,
        };
        expect(pluginCommands({ ...plugins[0], install }, all)).toEqual({
          ok: false,
          error: BAD_PLUGIN,
        });
      }
    }
  });
});
