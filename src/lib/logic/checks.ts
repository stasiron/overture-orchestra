import type { CheckMark } from "$lib/types-checks";
import type { Plan, PlanCheck } from "$lib/types-plans";

export interface ResolvedCheck {
  key: string;
  check: PlanCheck;
  done: boolean;
  changed: boolean;
  note: string;
}

export interface CheckGroup {
  name: string;
  items: ResolvedCheck[];
}

export interface PlanChecks {
  planId: string;
  title: string;
  slug: string;
  done: number;
  total: number;
  groups: CheckGroup[];
}

/** Storage key shared with Rust `checks::store`. */
export function checkKey(planId: string, checkId: string): string {
  return `${planId}|${checkId}`;
}

export function resolveCheck(
  planId: string,
  check: PlanCheck,
  marks: Record<string, CheckMark>,
): ResolvedCheck {
  const key = checkKey(planId, check.id);
  const mark = marks[key];
  if (!mark) {
    return { key, check, done: false, changed: false, note: "" };
  }
  const sameText = mark.text === check.text;
  return {
    key,
    check,
    done: mark.done && sameText,
    changed: !sameText,
    note: mark.note,
  };
}

/** Groups checks by `group`, preserving first-seen group order. */
export function groupChecks(items: ResolvedCheck[]): CheckGroup[] {
  const map = new Map<string, ResolvedCheck[]>();
  for (const item of items) {
    const name = item.check.group;
    const list = map.get(name);
    if (list) list.push(item);
    else map.set(name, [item]);
  }
  return Array.from(map, ([name, grouped]) => ({ name, items: grouped }));
}

/** Builds grouped check progress per plan; plans without checks are skipped. */
export function planChecks(
  plans: Plan[],
  marks: Record<string, CheckMark>,
): PlanChecks[] {
  const result: PlanChecks[] = [];
  for (const plan of plans) {
    if (plan.checks.length === 0) continue;
    const items = plan.checks.map((c) => resolveCheck(plan.id, c, marks));
    const done = items.filter((i) => i.done).length;
    result.push({
      planId: plan.id,
      title: plan.title,
      slug: plan.slug,
      done,
      total: items.length,
      groups: groupChecks(items),
    });
  }
  return result;
}

/** Counts checks that are not validly marked done across all plans. */
export function openChecksCount(
  plans: Plan[],
  marks: Record<string, CheckMark>,
): number {
  let open = 0;
  for (const plan of plans) {
    for (const check of plan.checks) {
      if (!resolveCheck(plan.id, check, marks).done) open += 1;
    }
  }
  return open;
}
