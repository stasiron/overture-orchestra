import type { BranchInfo, Plan, SessionInfo } from "$lib/types";

export interface QueueColumns {
  /** A task session works on the branch. */
  working: BranchInfo[];
  /** Own commits, no session working on it, its step not marked done yet. */
  open: BranchInfo[];
  /** The step is done in its branch and merges cleanly. */
  review: BranchInfo[];
  conflict: BranchInfo[];
  merged: BranchInfo[];
}

const live = (b: BranchInfo, sessions: SessionInfo[]) =>
  !!b.task &&
  sessions.some(
    (s) =>
      s.kind === "task" &&
      s.status !== "exited" &&
      s.planId === b.task?.planId &&
      s.step === b.task?.step,
  );

const doneInBranch = (b: BranchInfo, plans: Plan[]) =>
  !!b.task &&
  !!plans
    .find((p) => p.id === b.task?.planId)
    ?.steps.find((s) => s.id === b.task?.step)?.doneInBranch;

/** The merge queue: each branch in at most one column (merged, then conflict, working, review, open).
 *  A branch at its base's commit without own commits has nothing to merge and is left out. */
export function queueColumns(
  branches: BranchInfo[],
  plans: Plan[],
  sessions: SessionInfo[],
): QueueColumns {
  const q: QueueColumns = {
    working: [],
    open: [],
    review: [],
    conflict: [],
    merged: [],
  };
  for (const b of branches) {
    if (!b.base) continue;
    if (b.mergedIntoBase) q.merged.push(b);
    else if (b.conflict.state === "conflicts") q.conflict.push(b);
    else if (live(b, sessions)) q.working.push(b);
    else if (doneInBranch(b, plans) && b.conflict.state === "clean")
      q.review.push(b);
    else if (b.aheadBase > 0) q.open.push(b);
  }
  return q;
}
