import { notify } from "$lib/api/notify";
import type { TaskState } from "$lib/logic/board";
import * as wb from "$lib/logic/waveBar";
import { closeWavePrompt, type WaveStatus } from "$lib/logic/waves";
import { branchesStore } from "$lib/stores/branches.svelte";
import { plansStore } from "$lib/stores/plans.svelte";
import { sessionsStore } from "$lib/stores/sessions.svelte";
import type { BranchInfo, Plan } from "$lib/types";
import type { ReviewLevel } from "$lib/types-skills";

export const waveKey = (projectId: string, planId: string) =>
  `${projectId}|${planId}`;

/** "Close wave" orchestrators and closed-wave notices, per plan; kept while the board is not shown. */
class WavesStore {
  closing = $state<Record<string, wb.Closing>>({});
  notice = $state<Record<string, string>>({});
  /** Every terminal "Close wave" opened, per plan.
   *  shortcut: memory only, so restored terminals are not tracked; save with the session journal if needed. */
  opened = $state<Record<string, wb.Closing[]>>({});
  private seen: Record<string, wb.WaveSeen[]> = {};
  private checking = new Set<string>();

  /** Always a new orchestrator session, started with the request to close the wave;
   *  earlier ones whose wave is closed are closed, unless they work. */
  async close(
    plan: Plan,
    waves: WaveStatus[],
    wave: WaveStatus,
    branches: Record<number, BranchInfo>,
    review: ReviewLevel,
  ) {
    const projectId = plansStore.projectId;
    if (!projectId) return;
    const prompt = closeWavePrompt(plan, wave, branches, review);
    const pick = { planId: plan.id };
    const info = await plansStore.startOrchestrator(prompt, pick);
    if (!info) return;
    const c = { sessionId: info.id, wave: wave.index, stopped: false };
    const k = waveKey(projectId, plan.id);
    this.closing = { ...this.closing, [k]: c };
    const before = this.opened[k] ?? [];
    const stale = wb.staleClosers(before, waves, sessionsStore.list);
    this.opened[k] = [...before.filter((o) => !stale.includes(o.sessionId)), c];
    await Promise.all(stale.map((id) => sessionsStore.close(id)));
  }

  /** Runs whenever the board's waves change. `loaded` = the project's branches were read
   *  (before that every done step looks merged, so closing is not judged). */
  sync(
    projectId: string,
    plan: Plan,
    waves: WaveStatus[],
    states: Record<number, TaskState>,
    loaded: boolean,
  ) {
    const k = waveKey(projectId, plan.id);
    if (loaded) {
      for (const w of wb.newlyClosed(this.seen[k], waves))
        this.announce(k, wb.waveClosedText(plan, w, states));
      this.seen[k] = wb.seenOf(waves);
    } else delete this.seen[k];
    const c = this.closing[k];
    if (!c || !loaded) return;
    if (waves[c.wave]?.closed) return this.drop(k);
    const stopped = wb.closingStopped(c, sessionsStore.list);
    if (!stopped && c.stopped) this.closing[k] = { ...c, stopped: false };
    else if (stopped && !c.stopped && !this.checking.has(k)) {
      // Read the branches again first: a stale snapshot shows the merged wave as open.
      this.checking.add(k);
      branchesStore.load(projectId).finally(() => {
        this.checking.delete(k);
        const now = this.closing[k];
        if (now?.sessionId === c.sessionId)
          this.closing[k] = { ...now, stopped: true };
      });
    }
  }

  private announce(k: string, text: string) {
    this.notice = { ...this.notice, [k]: text };
    notify(text).catch(() => {});
  }

  drop(k: string) {
    delete this.closing[k];
  }

  dismiss(k: string) {
    delete this.notice[k];
  }
}

export const wavesStore = new WavesStore();
