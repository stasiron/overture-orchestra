import type { Limit, UsageReport } from "$lib/types";

export type Level = "ok" | "low" | "critical";

/** Percent left (0-100, rounded) from percent used; null when unknown. */
export function leftPct(used: number | null | undefined): number | null {
  if (used === null || used === undefined) return null;
  return Math.round(Math.min(100, Math.max(0, 100 - used)));
}

export function level(left: number): Level {
  return left > 40 ? "ok" : left > 15 ? "low" : "critical";
}

export interface Limits {
  fiveHour: Limit | null;
  sevenDay: Limit | null;
  atMs: number;
}

/** Plan limits from the newest report that has any (they are per account). */
export function latestLimits(reports: UsageReport[]): Limits | null {
  const withLimits = reports
    .filter((r) => r.fiveHour || r.sevenDay)
    .sort((a, b) => b.atMs - a.atMs);
  const r = withLimits[0];
  return r
    ? { fiveHour: r.fiveHour, sevenDay: r.sevenDay, atMs: r.atMs }
    : null;
}

/** "resets in 2h 14m" / "resets in 3d 4h"; null when unknown or past. */
export function resetText(
  resetsAtMs: number | null,
  nowMs: number,
): string | null {
  if (!resetsAtMs || resetsAtMs <= nowMs) return null;
  const min = Math.ceil((resetsAtMs - nowMs) / 60000);
  const d = Math.floor(min / 1440);
  const h = Math.floor((min % 1440) / 60);
  const m = min % 60;
  if (d > 0) return `resets in ${d}d ${h}h`;
  return h > 0 ? `resets in ${h}h ${m}m` : `resets in ${m}m`;
}

/** 200000 → "200k", 1000000 → "1M". */
export function tokens(n: number): string {
  return n >= 1_000_000
    ? `${+(n / 1_000_000).toFixed(1)}M`
    : `${Math.round(n / 1000)}k`;
}

/** What the last prompt cost so far; null before the first prompt. */
export function promptCost(r: UsageReport): number | null {
  if (r.costUsd == null || r.turnStartUsd == null) return null;
  // `/clear` starts the session cost over.
  return r.costUsd >= r.turnStartUsd ? r.costUsd - r.turnStartUsd : r.costUsd;
}

/** "Gemini Models" → "Gemini", "Claude and GPT models" → "Claude & GPT". */
export function groupLabel(name: string): string {
  return name
    .replace(/\s+models?$/i, "")
    .replace(/\s+and\s+/i, " & ")
    .trim();
}
