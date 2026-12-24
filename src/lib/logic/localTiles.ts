import type { AgentProfile, LocalModels, Provider } from "$lib/types";
import { checkModelName, isSafeModelName } from "./localContext";

export type LocalTile =
  | { kind: "agent"; key: string; agent: AgentProfile }
  | { kind: "setup"; key: string; name: string }
  | { kind: "chat"; key: string; name: string }
  | { kind: "empty"; key: string; subtitle: string };

/** Mirrors Rust `config::local_coder::is_own`. */
export function isLocalAgent(a: AgentProfile): boolean {
  return (
    a.id.startsWith("local-") &&
    a.args[0] === "launch" &&
    a.args[1] === "claude"
  );
}

/** Mirrors Rust `config::local_model::is_cloud_model`. */
export function isCloudModel(model: string): boolean {
  const trimmed = model.trim();
  const idx = trimmed.lastIndexOf(":");
  if (idx < 0) return false;
  const tag = trimmed
    .slice(idx + 1)
    .trim()
    .toLowerCase();
  return tag === "cloud" || (tag.endsWith("-cloud") && !tag.includes("/"));
}

function fullName(name: string): string {
  const trimmed = name.trim();
  const last = trimmed.split("/").pop() ?? trimmed;
  return last.includes(":") ? trimmed : `${trimmed}:latest`;
}

/** Mirrors Rust `config::model_names::variant_base`. */
function variantBase(name: string): string | null {
  const trimmed = name.trim();
  if (!trimmed.endsWith("k")) return null;
  const idx = trimmed.lastIndexOf("-2o-");
  if (idx < 0) return null;
  const base = trimmed.slice(0, idx);
  const k = trimmed.slice(idx + 4, -1);
  if (!/^\d+$/.test(k)) return null;
  const last = base.split("/").pop() ?? base;
  return last.includes(":") ? base : null;
}

function matchesModel(a: AgentProfile, modelName: string): boolean {
  const own = a.model ?? "";
  return fullName(variantBase(own) ?? own) === fullName(modelName);
}

/** Builds `ollama run <model>` after checking the model name and refusing cloud models. */
export function runModelCommand(command: string, model: string): string {
  checkModelName(model);
  if (isCloudModel(model)) {
    throw new Error(`Model ${model} runs in the cloud; choose a local model`);
  }
  return `${command.trim() || "ollama"} run ${model}`;
}

export interface LocalTilesInput {
  models: LocalModels | null;
  agents: AgentProfile[];
  disabledProviders: Provider[];
  agentsOnly?: boolean;
}

/** Tiles shown in the launcher's "Local models" group. */
export function buildLocalTiles({
  models,
  agents,
  disabledProviders,
  agentsOnly = false,
}: LocalTilesInput): LocalTile[] {
  const claudeOn = !disabledProviders.includes("claude");
  const localAgents = agents.filter(isLocalAgent);
  if (!models) {
    if (!claudeOn) return [];
    const existing = localAgents
      .filter((a) => a.enabled)
      .map((agent): LocalTile => ({ kind: "agent", key: agent.id, agent }));
    return existing.length > 0
      ? existing
      : [{ kind: "empty", key: "empty", subtitle: "Configure Ollama" }];
  }
  if (!models.ollamaVersion) {
    return [{ kind: "empty", key: "empty", subtitle: "Ollama not found" }];
  }
  if (models.models.length === 0) {
    return [{ kind: "empty", key: "empty", subtitle: "No models downloaded" }];
  }
  const tiles: LocalTile[] = [];
  for (const m of models.models) {
    if (isCloudModel(m.name)) continue;
    if (m.role === "coding") {
      if (!m.variantReady) {
        tiles.push({ kind: "setup", key: `setup:${m.name}`, name: m.name });
        continue;
      }
      if (!claudeOn) continue;
      const profile = localAgents.find((a) => matchesModel(a, m.name));
      if (profile) {
        if (profile.enabled) {
          tiles.push({ kind: "agent", key: profile.id, agent: profile });
        }
      } else {
        tiles.push({ kind: "setup", key: `setup:${m.name}`, name: m.name });
      }
    } else if (!agentsOnly && isSafeModelName(m.name)) {
      tiles.push({ kind: "chat", key: `chat:${m.name}`, name: m.name });
    }
  }
  return tiles;
}
