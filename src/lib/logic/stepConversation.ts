import type { BranchInfo, SessionInfo } from "$lib/types";

/** "Continue step N conversation" is offered when the step's worktree still exists
 *  and no session of the step is open (e.g. the orchestrator found a bug in the step). */
export function canContinue(
  branch: BranchInfo | undefined,
  live: SessionInfo | undefined,
): boolean {
  return !live && !!branch?.worktreePath;
}
