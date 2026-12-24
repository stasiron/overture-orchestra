import { invoke } from "@tauri-apps/api/core";
import type {
  AgentStats,
  CostReport,
  SessionSummary,
  TokenStats,
} from "$lib/types-history";

/** Sessions started at or after `fromMs`, newest first; one project (or all when null). */
export const historyList = (projectId: string | null, fromMs: number) =>
  invoke<SessionSummary[]>("history_list", { projectId, fromMs });

/** Per-agent numbers for the same range and scope. */
export const agentStats = (projectId: string | null, fromMs: number) =>
  invoke<AgentStats[]>("agent_stats", { projectId, fromMs });

/** Tokens per project and model over the last `days` days; one project or all. */
export const historyTokens = (projectId: string | null, days: number) =>
  invoke<TokenStats[]>("history_tokens", { projectId, days });

/** Cost and results per plan and per skill level for the same range and scope. */
export const historyCosts = (projectId: string | null, days: number) =>
  invoke<CostReport>("history_costs", { projectId, days });
