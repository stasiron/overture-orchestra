import { agyUsage, sessionsUsage } from "$lib/api/sessions";
import { providerEnabled } from "$lib/logic/agents";
import { latestLimits, type Limits } from "$lib/logic/usage";
import { configStore } from "$lib/stores/config.svelte";
import type { AgyUsage, UsageReport } from "$lib/types";

const POLL_MS = 3000;
/** agy is a separate program start, so its limits are read less often. */
const AGY_POLL_MS = 5 * 60 * 1000;

/** Context per session and plan limits, refreshed from the status line reports. */
class UsageStore {
  bySession = $state<Record<string, UsageReport>>({});
  limits = $state<Limits | null>(null);
  now = $state(Date.now());
  /** null while unknown or when agy is not installed. */
  agy = $state<AgyUsage | null>(null);
  agyError = $state<string | null>(null);
  agyLoading = $state(false);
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

  async refreshAgy() {
    if (
      !configStore.config ||
      !providerEnabled(configStore.config, "antigravity")
    ) {
      this.agy = null;
      this.agyError = null;
      return;
    }
    if (this.agyLoading) return;
    this.agyLoading = true;
    try {
      this.agy = await agyUsage();
      this.agyError = null;
    } catch (e) {
      this.agyError = String(e);
    }
    this.agyLoading = false;
  }

  start() {
    if (this.timer) return;
    this.refresh();
    this.refreshAgy();
    this.timer = setInterval(() => this.refresh(), POLL_MS);
    setInterval(() => this.refreshAgy(), AGY_POLL_MS);
  }
}

export const usageStore = new UsageStore();
