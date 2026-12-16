import * as api from "$lib/api/plans";
import { sessionsStore } from "$lib/stores/sessions.svelte";
import type { Plan, ProviderUsage } from "$lib/types";

export type ProjectView = "board" | "terminals";

function message(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}

/** Plans of the selected project, the board selection and provider limits. */
class PlansStore {
  projectId = $state<string | null>(null);
  plans = $state<Plan[]>([]);
  selectedSlug = $state<string | null>(null);
  usage = $state<ProviderUsage[]>([]);
  view = $state<ProjectView>("board");
  error = $state<string | null>(null);
  private started = false;

  plan = $derived(
    this.plans.find((p) => p.slug === this.selectedSlug) ??
      this.plans[0] ??
      null,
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
      this.selectedSlug = null;
      this.plans = [];
    }
    try {
      const plans = await api.plansList(projectId);
      if (this.projectId === projectId) this.plans = plans;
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
    try {
      const info = await api.taskStart({
        projectId: this.projectId,
        planSlug: this.plan.slug,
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

  async startOrchestrator(prompt: string | null): Promise<boolean> {
    if (!this.projectId) return false;
    try {
      const info = await api.orchestratorStart({
        projectId: this.projectId,
        prompt,
        cols: 120,
        rows: 30,
      });
      sessionsStore.apply(info);
      sessionsStore.focusId = info.id;
      this.view = "terminals";
      return true;
    } catch (e) {
      this.error = message(e);
      return false;
    }
  }

  /** Opens a project's board on one plan (from the Now overview). */
  async openPlan(projectId: string, slug: string) {
    await this.load(projectId);
    this.selectedSlug = slug;
    this.view = "board";
  }

  showTerminal(sessionId: string) {
    sessionsStore.focusId = sessionId;
    sessionsStore.maximizedId = null;
    this.view = "terminals";
  }
}

export const plansStore = new PlansStore();
