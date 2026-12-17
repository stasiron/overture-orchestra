// Mirrors of src-tauri/src/history/{mod.rs, stats.rs}.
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
