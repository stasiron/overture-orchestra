import type { Plan } from "$lib/types";

const RANK: Record<string, number> = {
  in_progress: 0,
  ready: 1,
  draft: 2,
  done: 3,
};

/** Plans to work on first (in progress, ready), then drafts and done ones; newest first inside each. */
export function sortPlans(plans: Plan[]): Plan[] {
  return [...plans].sort(
    (a, b) =>
      (RANK[a.status] ?? 2) - (RANK[b.status] ?? 2) ||
      b.modifiedMs - a.modifiedMs ||
      a.id.localeCompare(b.id),
  );
}

/** Where the plan lives, for its tile: the submodule path or "project". */
export const planRepoLabel = (plan: Plan) => plan.repo || "project";
