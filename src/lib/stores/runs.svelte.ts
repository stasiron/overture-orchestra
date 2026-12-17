import { historyList } from "$lib/api/history";
import type { SessionSummary } from "$lib/types-history";

const RANGE_MS = 30 * 86_400_000;

/** Recent sessions of the open project, for the board's "time and tokens" per step. */
class RunsStore {
  projectId = $state<string | null>(null);
  sessions = $state<SessionSummary[]>([]);

  async load(projectId: string) {
    this.projectId = projectId;
    try {
      const list = await historyList(projectId, Date.now() - RANGE_MS);
      if (projectId === this.projectId) this.sessions = list;
    } catch {
      // Without history the cards show only live sessions.
    }
  }
}

export const runsStore = new RunsStore();
