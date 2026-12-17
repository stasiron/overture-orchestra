import * as api from "$lib/api/history";
import type { SessionFilter } from "$lib/logic/stats";
import { fromMs } from "$lib/logic/stats";
import type { AgentStats, SessionSummary } from "$lib/types-history";

function message(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}

/** The History tab: past sessions and per-agent numbers of one project or all. */
class HistoryStore {
  projectId = $state<string | null>(null);
  days = $state(7);
  allProjects = $state(false);
  filter = $state<SessionFilter>({ agentId: "", planId: "" });
  sessions = $state<SessionSummary[]>([]);
  stats = $state<AgentStats[]>([]);
  loading = $state(false);
  error = $state<string | null>(null);

  async open(projectId: string) {
    if (projectId !== this.projectId) {
      this.projectId = projectId;
      this.filter = { agentId: "", planId: "" };
    }
    await this.refresh();
  }

  async refresh() {
    const projectId = this.projectId;
    if (!projectId) return;
    const scope = this.allProjects ? null : projectId;
    const from = fromMs(this.days, Date.now());
    this.loading = true;
    try {
      const [sessions, stats] = await Promise.all([
        api.historyList(scope, from),
        api.agentStats(scope, from),
      ]);
      if (projectId === this.projectId) {
        this.sessions = sessions;
        this.stats = stats;
        this.error = null;
      }
    } catch (e) {
      this.error = message(e);
    } finally {
      this.loading = false;
    }
  }
}

export const historyStore = new HistoryStore();
