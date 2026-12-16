import type { Plan } from "$lib/types";

export interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** [dependency, step] for every dependency between existing, different steps. */
export function edges(plan: Plan): [number, number][] {
  const ids = new Set(plan.steps.map((s) => s.id));
  return plan.steps.flatMap((s) =>
    s.dependsOn
      .filter((d) => d !== s.id && ids.has(d))
      .map((d): [number, number] => [d, s.id]),
  );
}

const r = (n: number) => Math.round(n * 10) / 10;

/** A curve from the right edge of `from` to the left edge of `to` (both in the same coordinates). */
export function curve(from: Box, to: Box): string {
  const x1 = from.x + from.w;
  const y1 = from.y + Math.min(from.h / 2, 24);
  const x2 = to.x;
  const y2 = to.y + Math.min(to.h / 2, 24);
  const bend = Math.max(24, Math.abs(x2 - x1) / 2);
  return `M${r(x1)},${r(y1)} C${r(x1 + bend)},${r(y1)} ${r(x2 - bend)},${r(y2)} ${r(x2)},${r(y2)}`;
}
