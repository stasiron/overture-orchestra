/** Rules for when each Git button is enabled, and why it is disabled. */
import type { GitAction } from "./gitCommands";
import { gitLesson } from "./gitLessons";
import { sameFolder } from "./gitTerminal";
import type { BranchInfo, SessionInfo } from "$lib/types";
import type { WorkStatus } from "$lib/types-git-work";

export type ActionState = { enabled: boolean; reason: string | null };
export type AgentSession = Pick<SessionInfo, "agentId" | "status" | "cwd">;
export type ActionOptions = {
  branch?: Pick<BranchInfo, "isCurrent" | "worktreePath">;
  isMergeCommit?: boolean;
};
type BaseBranch = Pick<
  BranchInfo,
  "name" | "upstream" | "upstreamGone" | "aheadUpstream"
>;
type Rule = (s: WorkStatus, o?: ActionOptions) => string | null;

export const AGENT_BUSY = "An agent is working in this folder";
const NO_REMOTE = "No server (remote) is set up for this repository";
const MERGING = "Finish or abort the current merge first";
const DETACHED = "Switch to a branch first (detached HEAD)";
const AGENT_SAFE = new Set(
  "fetch push stage stageAll unstage commit clone".split(" "),
);

export const repoFolder = (projectPath: string, repo: string) =>
  repo ? `${projectPath.replace(/[\\/]+$/, "")}/${repo}` : projectPath;

export const hasRunningAgent = (sessions: AgentSession[], repoPath: string) =>
  sessions.some(
    (s) =>
      s.agentId !== null &&
      s.status === "running" &&
      sameFolder(s.cwd, repoPath),
  );

export const pullAction = (s: WorkStatus | null): "pull" | "pullMerge" =>
  s && s.ahead > 0 && s.behind > 0 ? "pullMerge" : "pull";
export const defaultRemote = (s: WorkStatus | null): string =>
  s?.remotes.includes("origin") ? "origin" : (s?.remotes[0] ?? "origin");
export function mergeBaseTarget(
  branch: Pick<BranchInfo, "base">,
  branches: BaseBranch[],
): string | null {
  if (!branch.base) return null;
  const b = branches.find((x) => x.name === branch.base);
  return b?.upstream && !b.upstreamGone && b.aheadUpstream === 0
    ? b.upstream
    : branch.base;
}
export const needsDialog = (action: GitAction, gitLessons: boolean) =>
  gitLessons || gitLesson(action).risk === "danger";

const first = (...xs: (string | false | null | undefined)[]) =>
  xs.find((x): x is string => typeof x === "string") ?? null;
const hasStaged = (s: WorkStatus) => s.files.some((f) => f.staged !== null);
const pullRule =
  (ff: boolean): Rule =>
  (s) =>
    first(
      !s.branch && DETACHED,
      !s.remotes.length && NO_REMOTE,
      !s.upstream &&
        "This branch is not linked to the server yet — push it first",
      ff &&
        s.ahead > 0 &&
        s.behind > 0 &&
        "Both sides have new commits — use Pull and merge",
    );

const ALWAYS_RULES: Partial<Record<GitAction, Rule>> = {
  abortMerge: (s) => (!s.merging && "No merge is in progress") || null,
  fetch: (s) => (!s.remotes.length && NO_REMOTE) || null,
  stage: (s) =>
    first(
      !s.files.some((f) => f.unstaged || f.untracked || f.conflicted) &&
        "No unstaged changes to stage",
    ),
  stageAll: (s) => (!s.files.length && "No changes to stage") || null,
  unstage: (s) => (!hasStaged(s) && "No staged changes to unstage") || null,
  commit: (s) =>
    first(
      s.files.some((f) => f.conflicted) && "Resolve merge conflicts first",
      !hasStaged(s) && "Stage at least one file before committing",
    ),
};

const CLEAN_RULES: Partial<Record<GitAction, Rule>> = {
  stash: (s) => (!s.files.length && "No uncommitted changes to stash") || null,
  stashPop: (s) => (!s.stashes && "No stashes saved") || null,
  discard: (s) =>
    first(
      !s.files.some((f) => f.unstaged !== null) &&
        "No modified tracked files to discard",
    ),
  switch: (_, o) =>
    first(
      o?.branch?.isCurrent && "You are already on this branch",
      o?.branch?.worktreePath && "This branch is open in another worktree",
    ),
  mergeBase: (s) => (!s.branch && DETACHED) || null,
  pull: pullRule(true),
  pullMerge: pullRule(false),
  push: (s) =>
    first(
      !s.branch && DETACHED,
      !s.remotes.length && NO_REMOTE,
      s.upstream && s.behind > 0 && "The server has newer commits — pull first",
      s.upstream && s.ahead === 0 && "Everything is already on the server",
    ),
  undoCommit: (s) =>
    first(
      !s.branch && DETACHED,
      !s.headHasParent && "Cannot undo the first commit in a repository",
      s.headIsMerge && "Cannot undo a merge commit",
      s.upstream !== null &&
        s.ahead === 0 &&
        "This commit is already on the server — use Revert instead",
    ),
  revert: (s, o) =>
    first(
      !s.branch && DETACHED,
      (o?.isMergeCommit ?? s.headIsMerge) && "Cannot revert a merge commit",
    ),
};

export function actionState(
  action: GitAction,
  s: WorkStatus | null,
  sessions: AgentSession[],
  repoPath: string,
  opts?: ActionOptions,
): ActionState {
  if (action === "clone") return { enabled: true, reason: null };
  const reason = first(
    !s && "Repository status is not loaded yet",
    s &&
      !AGENT_SAFE.has(action) &&
      hasRunningAgent(sessions, repoPath) &&
      AGENT_BUSY,
    s && ALWAYS_RULES[action]?.(s, opts),
    s && !ALWAYS_RULES[action] && s.merging && MERGING,
    s && !ALWAYS_RULES[action] && CLEAN_RULES[action]?.(s, opts),
  );
  return { enabled: reason === null, reason };
}
