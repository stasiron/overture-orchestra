import type { Provider } from "./types";

// Mirrors of src-tauri/src/plan/*.rs.
export interface PlanStep {
  id: number;
  title: string;
  /** The full instruction the agent gets. */
  task: string;
  agentId: string;
  /** null = the agent's default level. */
  effort: string | null;
  dependsOn: number[];
  files: string[];
  verify: string | null;
  /** Skills of the agent's program the step should use. */
  skills: string[];
  /** Levels of always-on plugins, e.g. { ponytail: "ultra" } (no `@marketplace`). */
  modes: Record<string, string>;
  done: boolean;
  /** Done in the step's own worktree: waiting to be merged. */
  doneInBranch: boolean;
}

/** A manual test for the human (mirror of `PlanCheck`). */
export interface PlanCheck {
  id: string;
  text: string;
  /** What should happen; "" when not given. */
  expect: string;
  /** Section label in the Checks tab; "" = none. */
  group: string;
}

export type MarkerColor = "red" | "yellow" | "green" | "blue" | "purple";

/** A colored stop marker after a wave (mirror of `PlanMarker`). */
export interface PlanMarker {
  /** 1-based wave number. */
  afterWave: number;
  text: string;
  color: MarkerColor;
}

export interface Plan {
  /** "<slug>" or "<repo>/<slug>". */
  id: string;
  slug: string;
  /** "" = the project folder, else the submodule path. */
  repo: string;
  /** Relative to the project, e.g. "party-games/.tasks/login.plan.json". */
  file: string;
  title: string;
  status: string;
  targetBranch: string | null;
  goal: string;
  notes: string;
  steps: PlanStep[];
  checks: PlanCheck[];
  markers: PlanMarker[];
  /** Block starting steps (broken file, unknown agent, cycle…). */
  errors: string[];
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
  planId: string;
  step: number;
  cols: number;
  rows: number;
  overrideLimit: boolean;
}

/** Mirror of `plan::continue_step::ContinueRequest`. */
export interface ContinueRequest {
  projectId: string;
  planId: string;
  step: number;
}

export interface OrchestratorRequest {
  projectId: string;
  prompt: string | null;
  /** null = the agent from Settings → Orchestrator. */
  agentId?: string | null;
  /** null = the level from Settings (or the agent's default). */
  effort?: string | null;
  /** Plan this orchestrator is working on (e.g. "Close wave"). */
  planId?: string | null;
  cols: number;
  rows: number;
}
