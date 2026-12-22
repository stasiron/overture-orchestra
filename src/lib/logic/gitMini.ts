import type { BranchInfo, RepoSnapshot } from "$lib/types";
import type { Plan } from "$lib/types-plans";

export type MiniState = "conflict" | "work" | "commits" | "merged";

export type NodeState =
  "conflict" | "work" | "commits" | "merged" | "done" | "blocked" | "ready";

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

const STEP_BRANCH = /^2o\/(.+)\/step-(\d+)$/;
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

/** Counts plan steps and active non-plan branches by state for the mini-Git header. */
export function miniCounts(
  snaps: RepoSnapshot[],
  plans: Plan[],
): Partial<Record<NodeState, number>> {
  const counts: Partial<Record<NodeState, number>> = {};
  const inc = (s: NodeState) => {
    counts[s] = (counts[s] ?? 0) + 1;
  };
  const branches = new Map<string, BranchInfo>();
  const slugs = new Set(plans.map((p) => p.slug));
  for (const s of snaps)
    for (const b of s.branches) {
      if (b.name === s.defaultBranch) continue;
      const m = STEP_BRANCH.exec(b.name);
      if (m && slugs.has(m[1])) branches.set(b.name, b);
      else {
        const st = miniState(b);
        if (st) inc(st.state);
      }
    }
  for (const plan of plans) {
    const doneIds = new Set(plan.steps.filter((s) => s.done).map((s) => s.id));
    for (const step of plan.steps) {
      const b = branches.get(`2o/${plan.slug}/step-${step.id}`);
      const m = b ? miniState(b) : null;
      const state: NodeState =
        m?.state ??
        (step.done
          ? "done"
          : step.dependsOn.every((d) => doneIds.has(d))
            ? "ready"
            : "blocked");
      inc(state);
    }
  }
  return counts;
}

/** Tooltip text for a commit dot: branch names (if any), commit subject, and optional summaries. */
export function dotTooltip(
  refs: string[],
  subject: string,
  summaries: string[] = [],
): string {
  const parts: string[] = [];
  if (refs.length) parts.push(refs.join(", "));
  if (subject) parts.push(subject);
  for (const s of summaries) if (s) parts.push(s);
  return parts.join("\n");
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
