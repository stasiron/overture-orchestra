import { usageSample } from "$lib/api/monitor";
import { SAMPLE_MS, addSample } from "$lib/logic/monitor";
import type { UsageSample } from "$lib/types-monitor";

/** Live computer usage, kept in memory only; one timer for every view. */
class MonitorStore {
  samples = $state.raw<UsageSample[]>([]);
  private timer: ReturnType<typeof setInterval> | undefined;
  private busy = false;

  async poll() {
    if (this.busy || document.visibilityState !== "visible") return;
    this.busy = true;
    try {
      this.samples = addSample(this.samples, await usageSample());
    } catch {
      // Keep the last numbers; the next poll tries again.
    }
    this.busy = false;
  }

  start() {
    if (this.timer) return;
    this.poll();
    this.timer = setInterval(() => this.poll(), SAMPLE_MS);
  }
}

export const monitorStore = new MonitorStore();
