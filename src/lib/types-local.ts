import type { LocalModel } from "./logic/localModels";

export type { LocalModel, ModelFit, Recommendation } from "./logic/localModels";

// Mirrors of src-tauri/src/hardware/mod.rs.
export type GpuSource = "nvidia-smi" | "registry";

export interface Gpu {
  name: string;
  vramMb: number | null;
  freeMb: number | null;
  source: GpuSource;
}

export interface Hardware {
  gpus: Gpu[];
  ramMb: number;
}

// Mirrors of src-tauri/src/summary/catalog.rs.
export interface LocalModels {
  catalog: LocalModel[];
  ollamaVersion: string | null;
  downloaded: string[];
}

// Mirrors of src-tauri/src/summary/{mod.rs, request.rs}.
export type SummaryState = "none" | "pending" | "done" | "error";

export interface SummaryView {
  repo: string;
  /** "" = `headSha` is a single commit or merge. */
  branch: string;
  headSha: string;
  state: SummaryState;
  text: string | null;
  model: string | null;
  error: string | null;
}

export interface SummaryKey {
  projectId: string;
  repo: string;
  branch: string;
  headSha: string;
}

export interface SummaryRequest {
  projectId: string;
  repo: string;
  branch: string;
  base: string;
  headSha: string;
  stepTitle: string;
  stepTask: string;
  planId?: string | null;
  step?: number | null;
}

/** One commit or merge; its `SummaryView` and `SummaryKey` have `branch: ""` and `headSha` = `hash`. */
export interface CommitSummaryRequest {
  projectId: string;
  repo: string;
  /** The full hash. */
  hash: string;
}
