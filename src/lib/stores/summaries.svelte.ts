import * as api from "$lib/api/local";
import {
  commitKey,
  commitRequest,
  type CommitSelection,
} from "$lib/logic/commitSummary";
import {
  branchesToSummarize,
  buildSummaryRequest,
  summaryId,
  summaryKeysFor,
} from "$lib/logic/summary";
import { configStore } from "$lib/stores/config.svelte";
import { plansStore } from "$lib/stores/plans.svelte";
import type { BranchInfo, RepoSnapshot, SummaryView } from "$lib/types";

/** Branch summaries fetched from backend cache and updated live via `summary-updated`. */
class SummariesStore {
  views = $state<Record<string, SummaryView>>({});
  private started = false;

  init() {
    if (this.started) return;
    this.started = true;
    void api.onSummaryUpdated((view) => this.put(view));
  }

  get enabled(): boolean {
    const lm = configStore.config?.localModel;
    return !!lm?.enabled && !!lm.summaryModel;
  }

  private put(view: SummaryView) {
    const id = summaryId(view.branch, view.headSha);
    this.views = { ...this.views, [id]: view };
  }

  private putMany(list: SummaryView[]) {
    if (!list.length) return;
    const next = { ...this.views };
    for (const v of list) next[summaryId(v.branch, v.headSha)] = v;
    this.views = next;
  }

  /** Current summary view for a branch head, or undefined if not loaded yet. */
  of(branch: BranchInfo | undefined): SummaryView | undefined {
    return branch ? this.views[summaryId(branch.name, branch.head)] : undefined;
  }

  /** Lookup by branch name and head SHA (used by mini-Git nodes). */
  byKey(branch: string, headSha: string): SummaryView | undefined {
    return this.views[summaryId(branch, headSha)];
  }

  /** Reads the cached summary of one commit; never queues a new one. */
  async loadCommit(sel: CommitSelection) {
    const views = await api.summaryGet([commitKey(sel)]).catch(() => []);
    this.putMany(views.filter((v) => v.state !== "none"));
  }

  /** The click on "Summary" (`force`: "Summarize again") for one commit or merge. */
  async requestCommit(sel: CommitSelection, force: boolean) {
    const view = await api
      .commitSummaryRequest(commitRequest(sel), force)
      .catch((e): SummaryView => {
        const key = { repo: sel.repo, branch: "", headSha: sel.hash };
        const error = String(e);
        return { ...key, state: "error", text: null, model: null, error };
      });
    this.put(view);
  }

  /** Loads cached summaries for `snaps` and queues missing ones when summaries are enabled. */
  async sync(projectId: string, snaps: RepoSnapshot[]) {
    const keys = summaryKeysFor(projectId, snaps);
    if (!keys.length) return;
    const fetched = await api.summaryGet(keys).catch(() => [] as SummaryView[]);
    this.putMany(fetched);

    if (!this.enabled) return;
    const plans = plansStore.projectId === projectId ? plansStore.plans : [];
    const existing = new Map(Object.entries(this.views));
    const reqs = branchesToSummarize(projectId, snaps, plans, existing, true);
    await Promise.all(
      reqs.map((req) =>
        api
          .summaryRequest(req, false)
          .then((v) => this.put(v))
          .catch(() => null),
      ),
    );
  }

  /** "Summarize again" for one branch (forces regeneration even if cached or errored). */
  async retry(projectId: string, repo: string, branch: BranchInfo) {
    if (!this.enabled) return;
    const plans = plansStore.projectId === projectId ? plansStore.plans : [];
    const req = buildSummaryRequest(projectId, repo, branch, plans);
    if (!req) return;
    const view = await api.summaryRequest(req, true).catch(() => null);
    if (view) this.put(view);
  }
}

export const summariesStore = new SummariesStore();
