import type { BranchInfo, Plan, RepoSnapshot, SessionInfo } from "$lib/types";

/** The branches of a plan's steps (from their worktrees' task links), by step id. */
export function stepBranches(
  plan: Plan,
  snaps: RepoSnapshot[],
): Record<number, BranchInfo> {
  const out: Record<number, BranchInfo> = {};
  for (const s of snaps)
    for (const b of s.branches)
      if (b.task?.planId === plan.id) out[b.task.step] = b;
  return out;
}

/** Finished in its branch: the agent is not working, the branch has own commits,
 *  nothing is left uncommitted and it does not conflict with its base. */
export function readyToMerge(
  b: BranchInfo | undefined,
  live: SessionInfo | undefined,
): boolean {
  return (
    !!b &&
    !b.mergedIntoBase &&
    b.aheadBase > 0 &&
    b.uncommitted === 0 &&
    b.conflict.state !== "conflicts" &&
    live?.status !== "running"
  );
}

/** What keeps a stopped step from being merged, shown on its card. */
export function branchNote(
  b: BranchInfo | undefined,
  live: SessionInfo | undefined,
): string | null {
  if (!b || b.mergedIntoBase || live?.status === "running") return null;
  if (b.conflict.state === "conflicts") return "Conflicts with its base branch";
  if (b.uncommitted > 0)
    return `${b.uncommitted} uncommitted file${b.uncommitted === 1 ? "" : "s"}: ask the agent to commit`;
  return null;
}
