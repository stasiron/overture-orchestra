import type { AgentProfile } from "$lib/types";
import type { TokenStats } from "$lib/types-history";

export type AgentModelInfo = Pick<AgentProfile, "id" | "model" | "label">;

export interface ModelShare {
  model: string;
  input: number;
  output: number;
  total: number;
  /** Rounded percentage (0–100) of the group's total tokens. */
  pct: number;
  conversations: number;
  /** CSS variable from the `--lane-*` palette. */
  color: string;
}

export interface TokenGroup {
  projectId: string;
  input: number;
  output: number;
  total: number;
  conversations: number;
  models: ModelShare[];
}

export interface TokenSummary {
  total: TokenGroup;
  projects: TokenGroup[];
}

const PALETTE_SIZE = 8;

const laneColor = (index: number) => `var(--lane-${index % PALETTE_SIZE})`;

/** Compact count: 950, 12.3k, 1.2M, 1.5B. */
export function formatTokens(n: number): string {
  const v = Math.max(0, Math.round(n));
  if (v < 1_000) return String(v);
  if (v < 999_950) return `${(v / 1_000).toFixed(1).replace(/\.0$/, "")}k`;
  if (v < 999_950_000)
    return `${(v / 1_000_000).toFixed(1).replace(/\.0$/, "")}M`;
  return `${(v / 1_000_000_000).toFixed(1).replace(/\.0$/, "")}B`;
}

/** Reported model, or the agent profile's model/label when the status line omitted it. */
export function resolveModel(
  row: Pick<TokenStats, "model" | "agentId">,
  agents: AgentModelInfo[],
): string {
  if (row.model) return row.model;
  if (row.agentId) {
    const agent = agents.find((a) => a.id === row.agentId);
    if (agent) return agent.model || agent.label || agent.id;
    return row.agentId;
  }
  return "unknown";
}

interface Bucket {
  input: number;
  output: number;
  conversations: number;
}

function addBucket(map: Map<string, Bucket>, key: string, r: TokenStats) {
  const cur = map.get(key) ?? { input: 0, output: 0, conversations: 0 };
  cur.input += r.input ?? 0;
  cur.output += r.output ?? 0;
  cur.conversations += r.conversations;
  map.set(key, cur);
}

function toGroup(
  projectId: string,
  byModel: Map<string, Bucket>,
  colors: Map<string, string>,
): TokenGroup {
  let input = 0;
  let output = 0;
  let conversations = 0;
  for (const b of byModel.values()) {
    input += b.input;
    output += b.output;
    conversations += b.conversations;
  }
  const total = input + output;
  const models: ModelShare[] = [...byModel.entries()]
    .map(([model, b]) => {
      const mTotal = b.input + b.output;
      return {
        model,
        input: b.input,
        output: b.output,
        total: mTotal,
        pct: total > 0 ? Math.round((mTotal / total) * 100) : 0,
        conversations: b.conversations,
        color: colors.get(model) ?? laneColor(0),
      };
    })
    .sort((a, b) => b.total - a.total || a.model.localeCompare(b.model));
  return { projectId, input, output, total, conversations, models };
}

/** Tooltip summary for one model slice. */
export const modelTip = (m: ModelShare): string =>
  `${m.model}: ${formatTokens(m.total)} (${formatTokens(m.input)} in / ${formatTokens(m.output)} out, ${m.pct}%)`;

/** Aggregates token stats overall and per project, with stable model colors. */
export function summarizeTokens(
  rows: TokenStats[],
  agents: AgentModelInfo[],
): TokenSummary {
  const overall = new Map<string, Bucket>();
  const perProject = new Map<string, Map<string, Bucket>>();
  for (const r of rows) {
    // Claude Code rows have no token totals; see `logic/tokensByModel.ts`.
    if (!r.input && !r.output) continue;
    const model = resolveModel(r, agents);
    addBucket(overall, model, r);
    let proj = perProject.get(r.projectId);
    if (!proj) {
      proj = new Map();
      perProject.set(r.projectId, proj);
    }
    addBucket(proj, model, r);
  }
  const ordered = [...overall.entries()].sort(
    (a, b) =>
      b[1].input + b[1].output - (a[1].input + a[1].output) ||
      a[0].localeCompare(b[0]),
  );
  const colors = new Map(ordered.map(([m], i) => [m, laneColor(i)]));
  const total = toGroup("", overall, colors);
  const projects = [...perProject.entries()]
    .map(([pid, map]) => toGroup(pid, map, colors))
    .sort(
      (a, b) => b.total - a.total || a.projectId.localeCompare(b.projectId),
    );
  return { total, projects };
}
