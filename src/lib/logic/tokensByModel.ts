import type { TokenStats } from "$lib/types-history";
import { sumUsd } from "./cost";
import { resolveModel, summarizeTokens, type AgentModelInfo } from "./tokens";

export interface ModelRow {
  model: string;
  label: string;
  /** Null (with `output`, `total` and `share`) for Claude Code: it reports no totals. */
  input: number | null;
  output: number | null;
  total: number | null;
  /** Rounded percentage (0–100) of total tokens across all models. */
  share: number | null;
  costUsd: number | null;
  conversations: number;
  /** CSS variable from the `--lane-*` palette (matches TokensPanel). */
  color: string;
}

function modelLabel(model: string, agents: AgentModelInfo[]): string {
  const match = agents.find((a) => a.model === model);
  return match?.label || model;
}

/** Claude Code rows by model: cost only, most expensive first. */
function costOnly(stats: TokenStats[], agents: AgentModelInfo[]): ModelRow[] {
  const rows = new Map<string, ModelRow>();
  for (const s of stats) {
    if (s.input !== null) continue;
    const model = resolveModel(s, agents);
    const row = rows.get(model);
    rows.set(model, {
      model,
      label: modelLabel(model, agents),
      input: null,
      output: null,
      total: null,
      share: null,
      costUsd: sumUsd([row?.costUsd ?? null, s.costUsd]),
      conversations: (row?.conversations ?? 0) + s.conversations,
      color: "var(--text-muted)",
    });
  }
  return [...rows.values()].sort((a, b) => (b.costUsd ?? 0) - (a.costUsd ?? 0));
}

/** One row per model: Claude Code's by cost, then the others by total tokens. */
export function byModel(
  stats: TokenStats[],
  agents: AgentModelInfo[],
): ModelRow[] {
  const counted = stats.filter((s) => s.input !== null);
  const rows = summarizeTokens(counted, agents).total.models.map((m) => ({
    model: m.model,
    label: modelLabel(m.model, agents),
    input: m.input,
    output: m.output,
    total: m.total,
    share: m.pct,
    costUsd: sumUsd(
      counted
        .filter((s) => resolveModel(s, agents) === m.model)
        .map((s) => s.costUsd),
    ),
    conversations: m.conversations,
    color: m.color,
  }));
  return [...costOnly(stats, agents), ...rows];
}
