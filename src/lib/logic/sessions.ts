import type { SessionInfo } from "$lib/types";

/** Sessions grouped by project id, each group in start order. */
export function sessionsByProject(
  list: SessionInfo[],
): Record<string, SessionInfo[]> {
  const out: Record<string, SessionInfo[]> = {};
  for (const s of [...list].sort((a, b) => a.startedAtMs - b.startedAtMs)) {
    (out[s.projectId] ??= []).push(s);
  }
  return out;
}

export function waitingCount(list: SessionInfo[], projectId: string): number {
  return list.filter((s) => s.projectId === projectId && s.status === "waiting")
    .length;
}

/** Replaces the session with the same id, or appends it. Does not mutate. */
export function upsertSession(
  list: SessionInfo[],
  info: SessionInfo,
): SessionInfo[] {
  const i = list.findIndex((s) => s.id === info.id);
  if (i < 0) return [...list, info];
  const next = [...list];
  next[i] = info;
  return next;
}

export interface ProjectGroup<P> {
  project: P;
  sessions: SessionInfo[];
}

/** Non-empty groups in the order of the project list; unknown projects are left out. */
export function groupByProject<P extends { id: string }>(
  list: SessionInfo[],
  projects: P[],
): ProjectGroup<P>[] {
  const by = sessionsByProject(list);
  return projects
    .filter((p) => by[p.id]?.length)
    .map((p) => ({ project: p, sessions: by[p.id] }));
}
