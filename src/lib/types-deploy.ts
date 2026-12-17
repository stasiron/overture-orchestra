// Mirrors of src-tauri/src/deploy/model.rs.
import type { GitHubStatus } from "./types-git";

export type DeploySource = "github" | "release" | "tag";
export type DeployState =
  "success" | "failure" | "pending" | "inactive" | "unknown";

export interface Deployment {
  source: DeploySource;
  /** GitHub deployment id (0 for releases and tags). */
  id: number;
  /** Environment; for releases "latest" | "pre-release" | "", for tags "". */
  environment: string;
  production: boolean;
  gitRef: string | null;
  sha: string | null;
  state: DeployState;
  url: string | null;
  createdMs: number;
  description: string | null;
}

export interface EnvironmentView {
  name: string;
  production: boolean;
  latest: Deployment;
  /** Newest first, the latest included. */
  history: Deployment[];
  /** Local branches containing the deployed commit; null = the commit is not local. */
  branchesContaining: string[] | null;
}

export interface MatrixRow {
  branch: string;
  /** contains: the branch's head is deployed there; null = the deployed commit is not local. */
  cells: { env: string; contains: boolean | null }[];
}

export interface NoteExcerpt {
  planId: string;
  planTitle: string;
  line: string;
}

export interface DeployOverview {
  repo: string;
  github: GitHubStatus;
  environments: EnvironmentView[];
  releases: Deployment[];
  tags: Deployment[];
  matrix: MatrixRow[];
  notes: NoteExcerpt[];
  warnings: string[];
  takenAtMs: number;
}
