import { sessionsUsage } from "$lib/api/sessions";
import { latestLimits, type Limits } from "$lib/logic/usage";
import type { UsageReport } from "$lib/types";

const POLL_MS = 3000;

/** Context per session and plan limits, refreshed from the status line reports. */
class UsageStore {
  bySession = $state<Record<string, UsageReport>>({});
  limits = $state<Limits | null>(null);
  now = $state(Date.now());
  private timer: ReturnType<typeof setInterval> | undefined;

  async refresh() {
    try {
      const reports = await sessionsUsage();
      this.bySession = Object.fromEntries(reports.map((r) => [r.sessionId, r]));
      this.limits = latestLimits(reports);
    } catch {
      // Keep the last numbers; the next poll tries again.
    }
    this.now = Date.now();
  }

  start() {
    if (this.timer) return;
    this.refresh();
    this.timer = setInterval(() => this.refresh(), POLL_MS);
  }
}

export const usageStore = new UsageStore();
