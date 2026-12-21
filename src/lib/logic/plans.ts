import type { AgentProfile, Plan, PlanStep, Project } from "$lib/types";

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

/** True when starting `step` should first ask whether 2O may trust Antigravity worktrees. */
export function needsAgyTrustPrompt(
  project: Pick<Project, "trustAgyWorktrees"> | null | undefined,
  step: Pick<PlanStep, "agentId"> | null | undefined,
  agents: Pick<AgentProfile, "id" | "provider">[],
): boolean {
  if (!project || project.trustAgyWorktrees !== null || !step) return false;
  return agents.some(
    (a) => a.id === step.agentId && a.provider === "antigravity",
  );
}
