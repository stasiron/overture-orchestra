import type { BranchInfo } from "$lib/types";
import type { MiniNode, NodeState } from "./gitMiniGraph";

export type MiniState = "conflict" | "work" | "commits" | "merged";

export const NODE_COLORS: Record<NodeState, string> = {
  conflict: "var(--danger)",
  work: "var(--state-running)",
  commits: "var(--state-merge)",
  merged: "var(--state-done)",
  done: "var(--state-done)",
  ready: "var(--state-ready)",
  blocked: "var(--state-blocked)",
};

export interface CountDot {
  key: string;
  color: string;
  count: number;
  title: string;
}

const plural = (n: number, word: string) => `${n} ${word}${n === 1 ? "" : "s"}`;

/** Where one branch is, or null when there is nothing to show (no work, no commits). */
export function miniState(
  b: BranchInfo,
): { state: MiniState; label: string } | null {
  if (b.conflict.state === "conflicts" || b.conflictsWith.length)
    return { state: "conflict", label: "conflict" };
  if (b.mergedIntoBase) return { state: "merged", label: "merged" };
  if (b.uncommitted > 0)
    return { state: "work", label: plural(b.uncommitted, "file") };
  if (b.aheadBase > 0)
    return { state: "commits", label: plural(b.aheadBase, "commit") };
  if (b.worktreePath) return { state: "work", label: "starting" };
  return null;
}

/** Symbol inside a 14 px node circle: ! for conflict, ✓ for merged, step number otherwise. */
export function nodeGlyph(node: MiniNode): string {
  if (node.state === "conflict") return "!";
  if (node.state === "merged") return "✓";
  return node.step !== undefined ? String(node.step) : "";
}

/** Summary dots for the mini-Git header (non-zero states only, merged + done share one dot). */
export function countDots(
  counts: Partial<Record<NodeState, number>>,
): CountDot[] {
  const dots: CountDot[] = [];
  const push = (key: string, color: string, count: number, title: string) => {
    if (count > 0) dots.push({ key, color, count, title });
  };
  const conflict = counts.conflict ?? 0;
  const work = counts.work ?? 0;
  const commits = counts.commits ?? 0;
  const merged = counts.merged ?? 0;
  const done = counts.done ?? 0;
  const ready = counts.ready ?? 0;
  const blocked = counts.blocked ?? 0;

  push(
    "conflict",
    NODE_COLORS.conflict,
    conflict,
    plural(conflict, "conflict"),
  );
  push("work", NODE_COLORS.work, work, `${work} in progress`);
  push("commits", NODE_COLORS.commits, commits, `${commits} with commits`);
  if (merged + done > 0) {
    const parts = [
      merged ? `${merged} merged` : "",
      done ? `${done} done` : "",
    ].filter(Boolean);
    push("done", NODE_COLORS.done, merged + done, parts.join(", "));
  }
  push("ready", NODE_COLORS.ready, ready, `${ready} ready`);
  push("blocked", NODE_COLORS.blocked, blocked, `${blocked} blocked`);
  return dots;
}
