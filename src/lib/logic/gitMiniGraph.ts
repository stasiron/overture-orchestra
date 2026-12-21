import type { BranchInfo, RepoSnapshot, SessionInfo } from "$lib/types";
import type { Plan } from "$lib/types-plans";
import { miniState, type MiniState } from "./gitMini";

const ORDER: MiniState[] = ["conflict", "work", "commits", "merged"];

export type NodeState =
  "conflict" | "work" | "commits" | "merged" | "done" | "blocked" | "ready";

export interface MiniNode {
  key: string;
  step?: number;
  branch?: string;
  head?: string;
  state: NodeState;
  running: boolean;
  /** Full branch name or step, plus the state in English. */
  title: string;
}

export interface MiniRow {
  key: string;
  label: string;
  nodes: MiniNode[];
  /** Nodes cut off by the per-row limit. */
  more: number;
}

export interface MiniGraph {
  rows: MiniRow[];
  /** Rows cut off by the row limit. */
  moreRows: number;
  counts: Partial<Record<NodeState, number>>;
}

export const MAX_ROWS = 4;
export const MAX_NODES = 12;
const STEP_BRANCH = /^2o\/(.+)\/step-(\d+)$/;

const STATE_TEXT: Record<NodeState, string> = {
  conflict: "conflict",
  work: "work in progress",
  commits: "commits, not merged",
  merged: "merged",
  done: "done",
  blocked: "blocked",
  ready: "ready",
};

const slugOf = (id: string) => id.slice(id.lastIndexOf("/") + 1);

/** One circle per plan step (in id order) and an "other" row for branches outside the plans. */
export function miniGraph(
  snaps: RepoSnapshot[],
  plans: Plan[],
  sessions: SessionInfo[],
): MiniGraph {
  const branches = new Map<string, BranchInfo>();
  const others: MiniNode[] = [];
  const slugs = new Set(plans.map((p) => p.slug));
  for (const s of snaps)
    for (const b of s.branches) {
      if (b.name === s.defaultBranch) continue;
      const m = STEP_BRANCH.exec(b.name);
      if (m && slugs.has(m[1])) branches.set(b.name, b);
      else {
        const st = miniState(b);
        if (st)
          others.push({
            key: `${s.repo}:${b.name}`,
            branch: b.name,
            head: b.head,
            state: st.state,
            running: false,
            title: `${b.name} — ${st.label}`,
          });
      }
    }
  others.sort(
    (a, b) =>
      ORDER.indexOf(a.state as MiniState) - ORDER.indexOf(b.state as MiniState),
  );

  const rows: MiniRow[] = plans.map((plan) => {
    const doneIds = new Set(plan.steps.filter((s) => s.done).map((s) => s.id));
    const nodes = [...plan.steps]
      .sort((a, b) => a.id - b.id)
      .map((step): MiniNode => {
        const name = `2o/${plan.slug}/step-${step.id}`;
        const b = branches.get(name);
        const m = b ? miniState(b) : null;
        const state: NodeState =
          m?.state ??
          (step.done
            ? "done"
            : step.dependsOn.every((d) => doneIds.has(d))
              ? "ready"
              : "blocked");
        const running = sessions.some(
          (s) =>
            s.planId === plan.id &&
            s.step === step.id &&
            s.status === "running",
        );
        const what = m ? `${name} — ${m.label}` : `Step ${step.id}`;
        const text = STATE_TEXT[state];
        return {
          key: `${plan.id}#${step.id}`,
          step: step.id,
          branch: b?.name,
          head: b?.head,
          state,
          running,
          title: m ? `${what} (${text})` : `${what}: ${text}`,
        };
      });
    return {
      key: plan.id,
      label: slugOf(plan.id).slice(0, 14),
      nodes,
      more: 0,
    };
  });
  if (others.length)
    rows.push({ key: "other", label: "other", nodes: others, more: 0 });

  const counts: Partial<Record<NodeState, number>> = {};
  for (const r of rows)
    for (const n of r.nodes) counts[n.state] = (counts[n.state] ?? 0) + 1;
  const shown = rows.slice(0, MAX_ROWS).map((r) => ({
    ...r,
    nodes: r.nodes.slice(0, MAX_NODES),
    more: Math.max(0, r.nodes.length - MAX_NODES),
  }));
  return { rows: shown, moreRows: Math.max(0, rows.length - MAX_ROWS), counts };
}
