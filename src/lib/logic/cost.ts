import type { PlanCost } from "$lib/types-history";

/** An unknown cost is "–", never $0.00. */
export const usd = (n: number | null): string =>
  n === null ? "–" : `$${n.toFixed(2)}`;

/** The sum of the known amounts; null when there is none. */
export function sumUsd(values: (number | null)[]): number | null {
  const known = values.filter((v) => v !== null);
  return known.length ? known.reduce((a, b) => a + b, 0) : null;
}

/** Fewer steps than this in a row say nothing about a skill level. */
export const MIN_STEPS = 10;

export function planLabel(row: PlanCost, project: string | null): string {
  if (row.kind === "noPlan") return "Orchestrator without a plan";
  if (row.kind === "terminals") return "Terminals";
  return project ? `${project} · ${row.planId}` : (row.planId ?? "");
}
