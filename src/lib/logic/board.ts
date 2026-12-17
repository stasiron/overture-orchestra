import type {
  AgentProfile,
  BranchInfo,
  Plan,
  PlanStep,
  SessionInfo,
} from "$lib/types";
import { doneUnmerged, readyToMerge } from "./stepBranch";

export type TaskState =
  "done" | "merge-pending" | "running" | "waiting" | "ready" | "blocked";

export const TASK_STATES: TaskState[] = [
  "ready",
  "running",
  "waiting",
  "blocked",
  "merge-pending",
  "done",
];

export const STATE_LABELS: Record<TaskState, string> = {
  ready: "Ready",
  running: "Running",
  waiting: "Waiting",
  blocked: "Blocked",
  "merge-pending": "Ready to merge",
  done: "Done",
};

/** The live task session of a step, if any. */
export function stepSession(
  plan: Plan,
  step: number,
  sessions: SessionInfo[],
): SessionInfo | undefined {
  return sessions.find(
    (s) =>
      s.kind === "task" &&
      s.planId === plan.id &&
      s.step === step &&
      s.status !== "exited",
  );
}

/** A dependency counts only once merged (done), not when done in its branch.
 *  A step is to merge when its agent marked it done in its branch, or its branch is finished (`readyToMerge`).
 *  Nothing in a draft plan is ready: the orchestrator marks the plan "ready" first. */
export function deriveStates(
  plan: Plan,
  sessions: SessionInfo[],
  branches: Record<number, BranchInfo> = {},
): Record<number, TaskState> {
  const isDone = (s: PlanStep) => s.done && !doneUnmerged(s, branches[s.id]);
  const done = new Set(plan.steps.filter(isDone).map((s) => s.id));
  const out: Record<number, TaskState> = {};
  const draft = plan.status === "draft";
  for (const s of plan.steps) {
    const live = stepSession(plan, s.id, sessions);
    if (isDone(s)) out[s.id] = "done";
    else if (
      (s.doneInBranch && live?.status !== "running") ||
      readyToMerge(branches[s.id], live)
    )
      out[s.id] = "merge-pending";
    else if (live)
      out[s.id] = live.status === "waiting" ? "waiting" : "running";
    else
      out[s.id] =
        !draft && s.dependsOn.every((d) => done.has(d)) ? "ready" : "blocked";
  }
  return out;
}

export interface AgentGroup {
  agentId: string;
  counts: Record<TaskState, number>;
  steps: PlanStep[];
}

const zero = (): Record<TaskState, number> =>
  Object.fromEntries(TASK_STATES.map((s) => [s, 0])) as Record<
    TaskState,
    number
  >;

/** Steps per agent used in the plan: agents in config order, then unknown ids. */
export function groupByAgent(
  plan: Plan,
  states: Record<number, TaskState>,
  agents: AgentProfile[],
): AgentGroup[] {
  const used = [...new Set(plan.steps.map((s) => s.agentId))];
  const known = agents.map((a) => a.id).filter((id) => used.includes(id));
  const order = [...known, ...used.filter((id) => !known.includes(id))];
  return order.map((agentId) => {
    const steps = plan.steps.filter((s) => s.agentId === agentId);
    const counts = zero();
    for (const s of steps) counts[states[s.id]]++;
    return { agentId, counts, steps };
  });
}

/** Ready steps → running/waiting steps that change one of the same files. */
export function fileConflicts(
  plan: Plan,
  states: Record<number, TaskState>,
): Record<number, number[]> {
  const active = plan.steps.filter(
    (s) => states[s.id] === "running" || states[s.id] === "waiting",
  );
  const out: Record<number, number[]> = {};
  for (const s of plan.steps.filter((x) => states[x.id] === "ready")) {
    const hits = active
      .filter((a) => a.files.some((f) => s.files.includes(f)))
      .map((a) => a.id);
    if (hits.length) out[s.id] = hits;
  }
  return out;
}

/** Done steps out of all steps. */
export function progress(plan: Plan): { done: number; total: number } {
  return {
    done: plan.steps.filter((s) => s.done).length,
    total: plan.steps.length,
  };
}
