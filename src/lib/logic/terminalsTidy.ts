import type { Plan, SessionInfo } from "$lib/types";

export type Scope = "project" | "all";

/** Sessions of one project, or of every project when `scope` is "all". */
export function scopedSessions(
  sessions: SessionInfo[],
  scope: Scope,
  projectId: string | null,
): SessionInfo[] {
  return scope === "all"
    ? sessions
    : sessions.filter((s) => s.projectId === projectId);
}

/** Session ids in `sessions` that are idle (not running) and not yet hidden. */
export function idleToHide(
  sessions: SessionInfo[],
  hidden: ReadonlySet<string>,
): string[] {
  return sessions
    .filter((s) => s.status !== "running" && !hidden.has(s.id))
    .map((s) => s.id);
}

/** Sessions in `sessions` that are currently visible (not hidden). */
export function visibleSessions(
  sessions: SessionInfo[],
  hidden: ReadonlySet<string>,
): SessionInfo[] {
  return sessions.filter((s) => !hidden.has(s.id));
}

/** Sessions in `sessions` that are currently hidden. */
export function hiddenSessions(
  sessions: SessionInfo[],
  hidden: ReadonlySet<string>,
): SessionInfo[] {
  return sessions.filter((s) => hidden.has(s.id));
}

/** True when a session update should automatically unhide its terminal. */
export function shouldUnhide(info: SessionInfo): boolean {
  return info.status === "running";
}

/** Returns a new Set with `ids` added (or the same reference if nothing changed). */
export function addHidden(hidden: Set<string>, ids: string[]): Set<string> {
  if (!ids.some((id) => !hidden.has(id))) return hidden;
  const next = new Set(hidden);
  for (const id of ids) next.add(id);
  return next;
}

/** Returns a new Set with `ids` removed (or the same reference if nothing changed). */
export function removeHidden(hidden: Set<string>, ids: string[]): Set<string> {
  if (!ids.some((id) => hidden.has(id))) return hidden;
  const next = new Set(hidden);
  for (const id of ids) next.delete(id);
  return next;
}

/** Task sessions whose step is already marked `done` in the main plan (merged). */
export function mergedTaskSessions(
  sessions: SessionInfo[],
  plans: Plan[],
  projectId?: string,
): SessionInfo[] {
  const doneSteps = new Map<string, Set<number>>();
  for (const p of plans) {
    const ids = new Set<number>();
    for (const st of p.steps) {
      if (st.done) ids.add(st.id);
    }
    if (ids.size > 0) doneSteps.set(p.id, ids);
  }
  return sessions.filter(
    (s) =>
      s.kind === "task" &&
      s.planId !== null &&
      s.step !== null &&
      (projectId === undefined || s.projectId === projectId) &&
      (doneSteps.get(s.planId)?.has(s.step) ?? false),
  );
}
