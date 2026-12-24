import { describe, expect, it } from "vitest";
import type { AgentProfile, InstalledModel, LocalModels } from "$lib/types";
import {
  buildLocalTiles,
  isCloudModel,
  isLocalAgent,
  runModelCommand,
} from "./localTiles";

const baseAgent: AgentProfile = {
  id: "local-qwen2-5-coder-14b",
  label: "qwen2.5-coder:14b",
  provider: "claude",
  command: "ollama",
  args: ["launch", "claude", "--model", "{model}", "--", "{prompt}"],
  instructionsArgs: ["--append-system-prompt-file", "{file}"],
  color: "#6B8E7F",
  model: "qwen2.5-coder:14b-2o-32k",
  efforts: [],
  defaultEffort: null,
  useFor: "",
  enabled: true,
  disabledEfforts: [],
};
const agent = (over: Partial<AgentProfile> = {}): AgentProfile => ({
  ...baseAgent,
  ...over,
});
const baseModel: InstalledModel = {
  name: "qwen2.5-coder:14b",
  recommendedRole: "coding",
  reason: "",
  role: "coding",
  tools: true,
  contextMax: 32768,
  context: 32768,
  weightsMb: 9000,
  kvBytesPerToken: 196608,
  variant: "qwen2.5-coder:14b-2o-32k",
  variantReady: true,
};
const model = (over: Partial<InstalledModel> = {}): InstalledModel => ({
  ...baseModel,
  ...over,
});
const list = (
  models: InstalledModel[],
  ollamaVersion: string | null = "0.6.0",
): LocalModels => ({
  catalog: [],
  ollamaVersion,
  downloaded: models.map((m) => m.name),
  models,
});
const tiles = (
  models: LocalModels | null,
  agents: AgentProfile[] = [],
  disabledProviders: ("claude" | "antigravity" | "codex" | "custom")[] = [],
  agentsOnly = false,
) => buildLocalTiles({ models, agents, disabledProviders, agentsOnly });

describe("isLocalAgent and isCloudModel", () => {
  it("matches only 2O local launch profiles", () => {
    expect(isLocalAgent(agent())).toBe(true);
    expect(isLocalAgent(agent({ id: "claude-opus", args: [] }))).toBe(false);
    expect(isLocalAgent(agent({ id: "local-hand", args: ["--model"] }))).toBe(
      false,
    );
  });
  it("matches Ollama cloud tags", () => {
    for (const c of ["gemma4:cloud", "gpt-oss:20b-cloud", "x:7B-CLOUD"]) {
      expect(isCloudModel(c)).toBe(true);
    }
    for (const l of ["cloud", "my-cloud", "cloud:7b", "host:5000/x-cloud"]) {
      expect(isCloudModel(l)).toBe(false);
    }
  });
});

describe("buildLocalTiles", () => {
  it("handles missing Ollama, empty list and unloaded state", () => {
    expect(tiles(list([], null))).toEqual([
      { kind: "empty", key: "empty", subtitle: "Ollama not found" },
    ]);
    expect(tiles(list([]))).toEqual([
      { kind: "empty", key: "empty", subtitle: "No models downloaded" },
    ]);
    const a = agent();
    expect(tiles(null, [a])).toEqual([{ kind: "agent", key: a.id, agent: a }]);
    expect(tiles(null, [a], ["claude"])).toEqual([]);
  });
  it("maps coding, unready, summary and cloud models", () => {
    const a = agent();
    const out = tiles(
      list([
        model(),
        model({ name: "qwen3:14b", variantReady: false }),
        model({ name: "gemma3:4b", role: "summary", variantReady: false }),
        model({
          name: "gpt-oss:20b-cloud",
          role: "summary",
          variantReady: false,
        }),
        model({ name: "bad;calc:7b", role: "summary", variantReady: false }),
      ]),
      [a],
    );
    expect(out).toEqual([
      { kind: "agent", key: a.id, agent: a },
      { kind: "setup", key: "setup:qwen3:14b", name: "qwen3:14b" },
      { kind: "chat", key: "chat:gemma3:4b", name: "gemma3:4b" },
    ]);
  });
  it("skips disabled profiles, disabled Claude, agentsOnly chat and falls back to setup", () => {
    const models = list([
      model(),
      model({ name: "gemma3:4b", role: "summary", variantReady: false }),
    ]);
    expect(tiles(models, [agent({ enabled: false })])).toEqual([
      { kind: "chat", key: "chat:gemma3:4b", name: "gemma3:4b" },
    ]);
    expect(tiles(models, [agent()], ["claude"], true)).toEqual([]);
    expect(tiles(list([model()]))).toEqual([
      {
        kind: "setup",
        key: "setup:qwen2.5-coder:14b",
        name: "qwen2.5-coder:14b",
      },
    ]);
  });
});

describe("runModelCommand", () => {
  it("builds ollama run and rejects unsafe or cloud names", () => {
    expect(runModelCommand(" ", "gemma3:4b")).toBe("ollama run gemma3:4b");
    expect(runModelCommand("ollama.exe", "me/m:1b")).toBe(
      "ollama.exe run me/m:1b",
    );
    expect(() => runModelCommand("ollama", "gemma4:cloud")).toThrow();
    for (const bad of ["", "a;calc", "a$(calc)", "a b", "-f", "a\nb"]) {
      expect(() => runModelCommand("ollama", bad)).toThrow();
    }
  });
});
