import { oneLine } from "./deploy";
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

/** Marked done in the main plan, but its branch still has own commits outside the base
 *  (an agent edited the main plan file): not done for the board or for dependent steps. */
export function doneUnmerged(
  step: { done: boolean },
  b: BranchInfo | undefined,
): boolean {
  return step.done && !!b && !b.mergedIntoBase && b.aheadBase > 0;
}

/** What keeps a stopped step from being merged, shown on its card. */
export function branchNote(
  b: BranchInfo | undefined,
  live: SessionInfo | undefined,
): string | null {
  if (!b || b.mergedIntoBase || live?.status === "running") return null;
  if (b.task?.done && b.aheadBase > 0)
    return "Marked done, but its branch is not merged";
  if (b.conflict.state === "conflicts") return "Conflicts with its base branch";
  if (b.uncommitted > 0)
    return `${b.uncommitted} uncommitted file${b.uncommitted === 1 ? "" : "s"}: ask the agent to commit`;
  return null;
}

/** Request for the orchestrator (for the model, so in Polish) to merge the finished steps; the human sends it. */
export function mergePrompt(
  plan: Plan,
  ids: number[],
  branches: Record<number, BranchInfo>,
): string {
  const list = ids
    .map(
      (id) =>
        `#${id} (\`${branches[id]?.name ?? `2o/${plan.slug}/step-${id}`}\`)`,
    )
    .join(", ");
  const target = plan.targetBranch
    ? `\`${plan.targetBranch}\``
    : "`targetBranch`";
  return oneLine(
    `Kroki ${list} planu \`${plan.file}\` są gotowe do scalenia. Przejrzyj je, scal do ${target},
     rozwiąż konflikty i uruchom testy projektu. Przy scalonych krokach ustaw "done": true w głównym pliku planu
     i zrób commit. Nie usuwaj gałęzi ani worktree kroków: 2O usuwa scalone sam.`,
  );
}
