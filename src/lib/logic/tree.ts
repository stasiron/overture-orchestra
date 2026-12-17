import type { Plan, PlanStep } from "$lib/types";
import type { TaskState } from "./board";

/** Layer of each step: 0 without dependencies, else 1 + the deepest dependency (cycles stop at 0). */
export function layerOf(plan: Plan): Record<number, number> {
  const byId = new Map(plan.steps.map((s) => [s.id, s]));
  const memo: Record<number, number> = {};
  const visiting = new Set<number>();
  const depth = (id: number): number => {
    if (id in memo) return memo[id];
    if (visiting.has(id)) return 0;
    visiting.add(id);
    const deps = (byId.get(id)?.dependsOn ?? []).filter(
      (d) => byId.has(d) && d !== id,
    );
    const d = deps.length ? 1 + Math.max(...deps.map(depth)) : 0;
    visiting.delete(id);
    return (memo[id] = d);
  };
  for (const s of plan.steps) depth(s.id);
  return memo;
}

/** Steps grouped by layer, left to right; inside a layer in plan order. */
export function layers(plan: Plan): PlanStep[][] {
  const of = layerOf(plan);
  const out: PlanStep[][] = [];
  for (const s of plan.steps) (out[of[s.id]] ??= []).push(s);
  return out.filter(Boolean);
}

/** Steps that wait directly for each step. */
export function dependents(plan: Plan): Record<number, number[]> {
  const out: Record<number, number[]> = {};
  for (const s of plan.steps) out[s.id] = [];
  for (const s of plan.steps)
    for (const d of s.dependsOn) if (d !== s.id) out[d]?.push(s.id);
  return out;
}

/** Steps that become ready once this step is merged: it is the only thing they still wait for. */
export function unlocks(plan: Plan, id: number): number[] {
  const done = new Set(plan.steps.filter((s) => s.done).map((s) => s.id));
  return plan.steps
    .filter((s) => !s.done && s.dependsOn.includes(id))
    .filter((s) => s.dependsOn.every((d) => d === id || done.has(d)))
    .map((s) => s.id);
}

/** Every step this one waits for, directly or not (to highlight its path). */
export function ancestorsOf(plan: Plan, id: number): Set<number> {
  const byId = new Map(plan.steps.map((s) => [s.id, s]));
  const out = new Set<number>();
  const stack = [...(byId.get(id)?.dependsOn ?? [])];
  while (stack.length) {
    const d = stack.pop()!;
    if (out.has(d) || d === id) continue;
    out.add(d);
    stack.push(...(byId.get(d)?.dependsOn ?? []));
  }
  return out;
}

/** Every step that waits for this one, directly or not. */
export function descendantsOf(plan: Plan, id: number): Set<number> {
  const deps = dependents(plan);
  const out = new Set<number>();
  const stack = [...(deps[id] ?? [])];
  while (stack.length) {
    const d = stack.pop()!;
    if (out.has(d) || d === id) continue;
    out.add(d);
    stack.push(...(deps[d] ?? []));
  }
  return out;
}

/** Steps to highlight: hovered steps with everything that must be done before them,
 *  else the selected step with its whole path (before and after); null = nothing. */
export function highlighted(
  plan: Plan,
  focus: number | null,
  hover: number[] | null,
): Set<number> | null {
  if (hover?.length)
    return new Set(hover.flatMap((id) => [id, ...ancestorsOf(plan, id)]));
  if (focus === null) return null;
  return new Set([
    focus,
    ...ancestorsOf(plan, focus),
    ...descendantsOf(plan, focus),
  ]);
}

/** Steps the human can start now. */
export const readyNow = (plan: Plan, states: Record<number, TaskState>) =>
  plan.steps.filter((s) => states[s.id] === "ready");
