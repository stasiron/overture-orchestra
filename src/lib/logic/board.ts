import type { AgentProfile, Plan, PlanStep, SessionInfo } from "$lib/types";

export type TaskState =
  | "done"
  | "merge-pending"
  | "running"
  | "waiting"
  | "ready"
  | "blocked"
  | "unassigned";

export const TASK_STATES: TaskState[] = [
  "ready",
  "running",
  "waiting",
  "blocked",
  "merge-pending",
  "done",
  "unassigned",
];

export const STATE_LABELS: Record<TaskState, string> = {
  ready: "Ready",
  running: "Running",
  waiting: "Waiting",
  blocked: "Blocked",
  "merge-pending": "To merge",
  done: "Done",
  unassigned: "Unassigned",
};

/** The live task session of a step, if any (sessions of this project only). */
export function stepSession(
  plan: Plan,
  step: number,
  sessions: SessionInfo[],
): SessionInfo | undefined {
  return sessions.find(
    (s) =>
      s.kind === "task" &&
      s.planSlug === plan.slug &&
      s.step === step &&
      s.status !== "exited",
  );
}

/** A dependency counts only once merged (done), not when ticked in its branch. */
export function deriveStates(
  plan: Plan,
  sessions: SessionInfo[],
): Record<number, TaskState> {
  const done = new Set(plan.steps.filter((s) => s.done).map((s) => s.number));
  const out: Record<number, TaskState> = {};
  for (const s of plan.steps) {
    const live = stepSession(plan, s.number, sessions);
    if (s.done) out[s.number] = "done";
    else if (s.doneInBranch) out[s.number] = "merge-pending";
    else if (live)
      out[s.number] = live.status === "waiting" ? "waiting" : "running";
    else if (!s.agentId) out[s.number] = "unassigned";
    else
      out[s.number] = s.dependsOn.every((d) => done.has(d))
        ? "ready"
        : "blocked";
  }
  return out;
}

export interface AgentGroup {
  agentId: string | null;
  counts: Record<TaskState, number>;
  steps: PlanStep[];
}

const zero = (): Record<TaskState, number> =>
  Object.fromEntries(TASK_STATES.map((s) => [s, 0])) as Record<
    TaskState,
    number
  >;

/** One column per agent used in the plan (config order), then unknown agents, then unassigned. */
export function groupByAgent(
  plan: Plan,
  states: Record<number, TaskState>,
  agents: AgentProfile[],
): AgentGroup[] {
  const used = [...new Set(plan.steps.map((s) => s.agentId))];
  const known = agents.map((a) => a.id).filter((id) => used.includes(id));
  const unknown = used.filter(
    (id): id is string => !!id && !known.includes(id),
  );
  const order: (string | null)[] = [...known, ...unknown];
  if (used.includes(null)) order.push(null);
  return order.map((agentId) => {
    const steps = plan.steps.filter((s) => s.agentId === agentId);
    const counts = zero();
    for (const s of steps) counts[states[s.number]]++;
    return { agentId, counts, steps };
  });
}

/** Ready steps → running/waiting steps that change one of the same files. */
export function fileConflicts(
  plan: Plan,
  states: Record<number, TaskState>,
): Record<number, number[]> {
  const active = plan.steps.filter(
    (s) => states[s.number] === "running" || states[s.number] === "waiting",
  );
  const out: Record<number, number[]> = {};
  for (const s of plan.steps.filter((x) => states[x.number] === "ready")) {
    const hits = active
      .filter((a) => a.files.some((f) => s.files.includes(f)))
      .map((a) => a.number);
    if (hits.length) out[s.number] = hits;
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
