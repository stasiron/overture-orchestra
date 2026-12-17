import type { AgentStats, SessionSummary } from "$lib/types-history";

/** Ranges offered in the History tab, in days (180 = everything that is kept). */
export const RANGES = [7, 30, 180] as const;
const DAY_MS = 86_400_000;

export const fromMs = (days: number, now: number) => now - days * DAY_MS;

/** "45 s", "12 min", "1 h 05 min". */
export function formatSeconds(total: number): string {
  const s = Math.max(0, Math.round(total));
  if (s < 60) return `${s} s`;
  const min = Math.floor(s / 60);
  if (min < 60) return `${min} min`;
  return `${Math.floor(min / 60)} h ${String(min % 60).padStart(2, "0")} min`;
}

/** Length of a session; a live one counts to `now`, an unfinished past one is unknown. */
export function sessionLength(
  s: SessionSummary,
  live: boolean,
  now: number,
): string {
  const end = s.endedMs ?? (live ? now : null);
  return end === null ? "—" : formatSeconds((end - s.startedMs) / 1000);
}

/** How the session ended, in words for the list. */
export function outcome(s: SessionSummary, live: boolean): string {
  if (live) return "running";
  if (s.endedMs === null) return "closed with 2O";
  if (s.exitCode === 0) return "finished";
  return s.exitCode === null ? "ended" : `exit code ${s.exitCode}`;
}

export interface SessionFilter {
  agentId: string;
  planId: string;
}

/** Empty filter fields match everything. */
export function filterSessions(
  list: SessionSummary[],
  f: SessionFilter,
): SessionSummary[] {
  return list.filter(
    (s) =>
      (!f.agentId || s.agentId === f.agentId) &&
      (!f.planId || s.planId === f.planId),
  );
}

/** Distinct non-empty values of one field, sorted. */
export function options(
  list: SessionSummary[],
  key: "agentId" | "planId",
): string[] {
  const set = new Set(list.map((s) => s[key]).filter((v): v is string => !!v));
  return [...set].sort();
}

/** Share of sessions that were reruns of a step, as "25%" ("—" with no sessions). */
export function rerunShare(a: AgentStats): string {
  return a.sessions ? `${Math.round((a.reruns / a.sessions) * 100)}%` : "—";
}
