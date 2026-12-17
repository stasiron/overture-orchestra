import type { CleanupItem, RepoSnapshot, SessionInfo } from "$lib/types";

const norm = (p: string) =>
  p.replace(/\\/g, "/").replace(/\/+$/, "").toLowerCase();

/** Merged step branches 2O removes without asking: a `2o/*` branch merged into its base,
 *  its step marked done in the main plan (or no step), nothing uncommitted, no live session
 *  in its worktree. The backend checks it all again and uses only safe git commands. */
export function autoCleanItems(
  snap: RepoSnapshot,
  sessions: SessionInfo[],
): CleanupItem[] {
  const busy = sessions
    .filter((s) => s.status !== "exited")
    .map((s) => norm(s.cwd));
  return snap.branches
    .filter(
      (b) =>
        b.name.startsWith("2o/") &&
        b.mergedIntoBase &&
        !b.isCurrent &&
        !!b.base &&
        b.uncommitted === 0 &&
        (!b.task || b.task.done) &&
        !(b.worktreePath && busy.includes(norm(b.worktreePath))),
    )
    .map((b) => ({
      branch: b.name,
      base: b.base ?? "",
      worktreePath: b.worktreePath,
    }));
}
