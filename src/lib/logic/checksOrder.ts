import type { CheckMark } from "$lib/types-checks";
import type { Plan } from "$lib/types-plans";
import { type CheckGroup, type PlanChecks, planChecks } from "./checks";

export type ChecksOrder = "newest" | "oldest";

/**
 * Orders plans by `modifiedMs`, reverses groups within each plan when
 * `order === "newest"`, and optionally hides validly done checks and empty
 * groups/plans.
 */
export function orderPlanChecks(
  plans: Plan[],
  marks: Record<string, CheckMark>,
  order: ChecksOrder,
  openOnly: boolean,
): PlanChecks[] {
  const sorted = [...plans].sort((a, b) =>
    order === "newest"
      ? b.modifiedMs - a.modifiedMs
      : a.modifiedMs - b.modifiedMs,
  );
  const built = planChecks(sorted, marks);
  const result: PlanChecks[] = [];

  for (const plan of built) {
    const orderedGroups =
      order === "newest" ? [...plan.groups].reverse() : plan.groups;
    const groups: CheckGroup[] = openOnly
      ? orderedGroups
          .map((g) => ({ name: g.name, items: g.items.filter((i) => !i.done) }))
          .filter((g) => g.items.length > 0)
      : orderedGroups;
    if (groups.length === 0) continue;
    result.push({ ...plan, groups });
  }
  return result;
}
