import type { Provider } from "./types";

// Mirrors of src-tauri/src/plan/*.rs.
export interface PlanStep {
  number: number;
  title: string;
  done: boolean;
  /** Ticked in the step's own worktree: waiting to be merged. */
  doneInBranch: boolean;
  agentId: string | null;
  dependsOn: number[];
  verify: string | null;
  files: string[];
}

export interface Plan {
  slug: string;
  file: string;
  title: string;
  status: string;
  targetBranch: string | null;
  steps: PlanStep[];
  handoff: string | null;
  warnings: string[];
  modifiedMs: number;
}

export interface ProviderUsage {
  provider: Provider;
  running: number;
  limit: number;
}

export interface TaskRequest {
  projectId: string;
  planSlug: string;
  step: number;
  cols: number;
  rows: number;
  overrideLimit: boolean;
}

export interface OrchestratorRequest {
  projectId: string;
  prompt: string | null;
  cols: number;
  rows: number;
}
