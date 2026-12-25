import * as api from "$lib/api/plans";
import { trustAgyDialog } from "$lib/components/board/trust-agy.svelte";
import { needsAgyTrustPrompt, sortPlans } from "$lib/logic/plans";
import { configStore } from "$lib/stores/config.svelte";
import { sessionsStore } from "$lib/stores/sessions.svelte";
import { terminalFlash } from "$lib/stores/terminalFlash.svelte";
import type { Plan, ProviderUsage, SessionInfo } from "$lib/types";

export type ProjectView =
  "board" | "terminals" | "git" | "map" | "checks" | "deploy" | "history";

function message(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}

/** Plans of the selected project, the board selection and provider limits. */
class PlansStore {
  projectId = $state<string | null>(null);
  plans = $state<Plan[]>([]);
  selectedId = $state<string | null>(null);
  /** The step shown in the side panel (and highlighted on the board). */
  focusStep = $state<number | null>(null);
  usage = $state<ProviderUsage[]>([]);
  view = $state<ProjectView>("board");
  error = $state<string | null>(null);
  private started = false;

  plan = $derived(
    this.plans.find((p) => p.id === this.selectedId) ?? this.plans[0] ?? null,
  );

  async init() {
    if (this.started) return;
    this.started = true;
    await api.onPlansChanged((id) => {
      if (id === this.projectId) this.load(id);
    });
  }

  /** Loads the project's plans (and starts watching them). */
  async load(projectId: string) {
    if (projectId !== this.projectId) {
      this.projectId = projectId;
      this.selectedId = null;
      this.focusStep = null;
      this.plans = [];
    }
    try {
      const plans = await api.plansList(projectId);
      if (this.projectId === projectId) this.plans = sortPlans(plans);
      this.error = null;
    } catch (e) {
      this.error = message(e);
    }
    this.refreshUsage();
  }

  async refreshUsage() {
    this.usage = await api.providerUsage().catch(() => this.usage);
  }

  /** Starts a step; on success shows its terminal. */
  async run(step: number, overrideLimit = false): Promise<boolean> {
    if (!this.projectId || !this.plan) return false;
    if (!(await this.confirmAgyTrust(step))) return false;
    try {
      const info = await api.taskStart({
        projectId: this.projectId,
        planId: this.plan.id,
        step,
        cols: 120,
        rows: 30,
        overrideLimit,
      });
      sessionsStore.apply(info);
      sessionsStore.focusId = info.id;
      this.view = "terminals";
      this.refreshUsage();
      return true;
    } catch (e) {
      this.error = message(e);
      return false;
    }
  }

  private async confirmAgyTrust(stepId: number): Promise<boolean> {
    const cfg = configStore.config;
    const project = cfg?.projects.find((p) => p.id === this.projectId);
    const step = this.plan?.steps.find((s) => s.id === stepId);
    if (!project || !needsAgyTrustPrompt(project, step, cfg?.agents ?? [])) {
      return true;
    }
    const trust = await trustAgyDialog.ask(project.name);
    if (trust === null) return false;
    try {
      await configStore.updateProject({ ...project, trustAgyWorktrees: trust });
      return true;
    } catch (e) {
      this.error = message(e);
      return false;
    }
  }

  /** Starts a new orchestrator session and shows it; null when it did not start. */
  async startOrchestrator(
    prompt: string | null,
    pick: Partial<Record<"agentId" | "effort" | "planId", string | null>> = {},
  ): Promise<SessionInfo | null> {
    if (!this.projectId) return null;
    try {
      const info = await api.orchestratorStart({
        projectId: this.projectId,
        prompt,
        agentId: pick.agentId ?? null,
        effort: pick.effort ?? null,
        planId: pick.planId ?? null,
        cols: 120,
        rows: 30,
      });
      sessionsStore.apply(info);
      sessionsStore.focusId = info.id;
      this.view = "terminals";
      return info;
    } catch (e) {
      this.error = message(e);
      return null;
    }
  }

  /** Opens a project's board on one plan (from the Now overview). */
  async openPlan(projectId: string, planId: string) {
    await this.load(projectId);
    this.selectPlan(planId);
    this.view = "board";
  }

  selectPlan(planId: string) {
    this.selectedId = planId;
    this.focusStep = null;
  }

  showTerminal(sessionId: string) {
    sessionsStore.focusId = sessionId;
    sessionsStore.maximizedId = null;
    this.view = sessionsStore.docked.has(sessionId) ? "git" : "terminals";
    terminalFlash.show(sessionId);
  }
}

export const plansStore = new PlansStore();
