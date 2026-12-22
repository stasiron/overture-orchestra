import { invoke } from "@tauri-apps/api/core";
import type {
  CleanupItem,
  CleanupResult,
  CommitInfo,
  DiffStat,
  GraphCommit,
  MergedInfo,
  GitHubStatus,
  PrInfo,
  RepoSnapshot,
  SessionInfo,
} from "$lib/types";

type Repo = { projectId: string; repo: string };

export const gitRepos = (projectId: string) =>
  invoke<string[]>("git_repos", { projectId });

export const gitSnapshot = (r: Repo) => invoke<RepoSnapshot>("git_snapshot", r);

export const gitBranchCommits = (
  r: Repo,
  branch: string,
  base: string | null,
) => invoke<CommitInfo[]>("git_branch_commits", { ...r, branch, base });

export const gitBranchDiff = (r: Repo, branch: string, base: string) =>
  invoke<DiffStat>("git_branch_diff", { ...r, branch, base });

export const gitBranchMerged = (r: Repo, branch: string, base: string) =>
  invoke<MergedInfo>("git_branch_merged", { ...r, branch, base });

/** Starts an agent in the branch's folder; `prompt` is for the human to send. */
export const gitFixStart = (r: Repo, branch: string, agentId: string) =>
  invoke<{ session: SessionInfo; prompt: string }>("git_fix_start", {
    ...r,
    branch,
    agentId,
  });

/** Local branches; with `includeRemote` the server's too. */
export const gitGraph = (r: Repo, includeRemote = false) =>
  invoke<GraphCommit[]>("git_graph", { ...r, includeRemote });

/** Rejects with a warning text (no gh, not logged in…). */
export const githubStatus = (r: Repo) =>
  invoke<GitHubStatus>("github_status", r);

export const githubPrs = (r: Repo) => invoke<PrInfo[]>("github_prs", r);

export const gitCleanupCandidates = (r: Repo) =>
  invoke<CleanupItem[]>("git_cleanup_candidates", r);

export const gitCleanupRun = (r: Repo, items: CleanupItem[]) =>
  invoke<CleanupResult[]>("git_cleanup_run", { ...r, items });
