// Mirrors of src-tauri/src/history/{mod.rs, stats.rs, tokens.rs, cost*.rs}.
import type { SessionKind } from "./types";

export interface SessionSummary {
  sessionId: string;
  projectId: string;
  agentId: string | null;
  kind: SessionKind;
  planId: string | null;
  step: number | null;
  title: string;
  startedMs: number;
  /** Null while running, or when 2O was closed before the session ended. */
  endedMs: number | null;
  waits: number;
  exitCode: number | null;
}

export interface AgentStats {
  agentId: string;
  sessions: number;
  /** Distinct plan steps whose session ended with exit code 0. */
  stepsDone: number;
  /** Extra sessions for a plan step that already had one. */
  reruns: number;
  avgDurationS: number;
  waits: number;
}

export interface TokenStats {
  projectId: string;
  /** The model the status line named; null when none was named. */
  model: string | null;
  /** Only when `model` is null: the agent profile, whose model the UI shows instead. */
  agentId: string | null;
  /** Null for Claude Code, which reports no conversation totals. */
  input: number | null;
  output: number | null;
  /** Estimate at API list prices; null when no conversation reported one. */
  costUsd: number | null;
  conversations: number;
}

export interface PlanCost {
  kind: "plan" | "noPlan" | "terminals";
  /** Empty (and `planId` null) for the two rows that are not plans. */
  projectId: string;
  planId: string | null;
  stepsUsd: number | null;
  orchestratorUsd: number | null;
  totalUsd: number | null;
  steps: number;
  /** Conversations of this row that reported no cost; the sums leave them out. */
  uncosted: number;
}

export interface SkillCost {
  agentId: string;
  /** The ponytail level 2O started the step with; "none" when it set none. */
  level: string;
  steps: number;
  medianUsd: number | null;
  /** Steps with more than one session. */
  reopened: number;
  bugs: number;
}

export interface CostReport {
  plans: PlanCost[];
  skills: SkillCost[];
}
