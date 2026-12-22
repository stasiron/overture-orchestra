// Mirrors of src-tauri/src/git/*.rs.
export interface CommitInfo {
  hash: string;
  short: string;
  subject: string;
  author: string;
  timeMs: number;
  /** feat, fix, docs… (null when the subject has no type). */
  kind: string | null;
  scope: string | null;
  breaking: boolean;
}

export type ConflictState =
  | { state: "clean" }
  | { state: "conflicts"; files: string[] }
  | { state: "unknown" };

export type BaseSource = "registry" | "heuristic" | "none";

export interface TaskLink {
  planId: string;
  step: number;
  stepTitle: string | null;
  /** Marked done (merged) in the main plan file. */
  done: boolean;
}

export interface BranchInfo {
  name: string;
  head: string;
  isCurrent: boolean;
  upstream: string | null;
  aheadUpstream: number;
  behindUpstream: number;
  upstreamGone: boolean;
  base: string | null;
  baseSource: BaseSource;
  aheadBase: number;
  behindBase: number;
  mergedIntoBase: boolean;
  worktreePath: string | null;
  /** Uncommitted files in that worktree: the agent's work in progress. */
  uncommitted: number;
  lastCommit: CommitInfo;
  task: TaskLink | null;
  conflict: ConflictState;
  /** Branches with the same base that would conflict with this one once either is merged. */
  conflictsWith: { branch: string; files: string[] }[];
}

export interface WorktreeInfo {
  path: string;
  branch: string | null;
  head: string;
  isMain: boolean;
}

export interface RepoSnapshot {
  /** "" = the project folder, else the submodule path. */
  repo: string;
  defaultBranch: string;
  branches: BranchInfo[];
  worktrees: WorktreeInfo[];
  dirty: boolean;
  warnings: string[];
  takenAtMs: number;
}

export interface FileStat {
  path: string;
  insertions: number;
  deletions: number;
}

export interface DiffStat {
  files: FileStat[];
  insertions: number;
  deletions: number;
}

export type GitHubState =
  "off" | "noRemote" | "noCli" | "signedOut" | "connected";

export interface GitHubStatus {
  state: GitHubState;
  /** "owner/name" of the GitHub remote. */
  remote: string | null;
}

export interface PrInfo {
  number: number;
  title: string;
  head: string;
  base: string;
  url: string;
  checks: "pending" | "success" | "failure" | "none";
}

export interface GraphCommit {
  hash: string;
  short: string;
  /** First parent first, then merged parents. */
  parents: string[];
  /** Local branches pointing at this commit. */
  refs: string[];
  /** Server branches pointing at this commit (`origin/x`); empty unless asked for. */
  remoteRefs: string[];
  subject: string;
  author: string;
  timeMs: number;
  kind: string | null;
}

export interface MergedInfo {
  /** The first commit on the base's own line that contains the branch. */
  via: CommitInfo | null;
  fastForward: boolean;
  /** The branch's commits the merge brought in, newest first. */
  commits: CommitInfo[];
}

export interface CleanupItem {
  branch: string;
  base: string;
  worktreePath: string | null;
}

export interface CleanupResult {
  branch: string;
  ok: boolean;
  message: string;
}
