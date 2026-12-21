import type { TokenStats } from "$lib/types-history";
import { summarizeTokens, type AgentModelInfo } from "./tokens";

export interface ModelRow {
  model: string;
  label: string;
  input: number;
  output: number;
  total: number;
  /** Rounded percentage (0–100) of total tokens across all models. */
  share: number;
  conversations: number;
  /** CSS variable from the `--lane-*` palette (matches TokensPanel). */
  color: string;
}

function modelLabel(model: string, agents: AgentModelInfo[]): string {
  const match = agents.find((a) => a.model === model);
  return match?.label || model;
}

/** Aggregates token stats by model, sorted by total descending. */
export function byModel(
  stats: TokenStats[],
  agents: AgentModelInfo[],
): ModelRow[] {
  return summarizeTokens(stats, agents).total.models.map((m) => ({
    model: m.model,
    label: modelLabel(m.model, agents),
    input: m.input,
    output: m.output,
    total: m.total,
    share: m.pct,
    conversations: m.conversations,
    color: m.color,
  }));
}
