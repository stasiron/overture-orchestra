import * as api from "$lib/api/git";
import { autoCleanItems } from "$lib/logic/autoClean";
import { pickRepo } from "$lib/logic/repos";
import { sessionsStore } from "$lib/stores/sessions.svelte";
import { summariesStore } from "$lib/stores/summaries.svelte";
import type { GraphCommit, RepoSnapshot } from "$lib/types";

/** Branch snapshots and commit graph of the selected project, shared by mini-Git and the board. */
class BranchesStore {
  projectId = $state<string | null>(null);
  snaps = $state<RepoSnapshot[]>([]);
  /** Commits for the mini-Git graph (from the repo chosen by `pickRepo`). */
  graph = $state<GraphCommit[]>([]);
  graphRepo = $state("");
  /** Step branches removed automatically since the project was opened. */
  cleaned = $state<string[]>([]);
  private cleaning = false;

  async load(projectId: string) {
    if (projectId !== this.projectId) {
      this.projectId = projectId;
      this.snaps = [];
      this.graph = [];
      this.graphRepo = "";
      this.cleaned = [];
    }
    const repos = await api.gitRepos(projectId).catch(() => [] as string[]);
    const snaps = await Promise.all(
      repos.map((repo) =>
        api.gitSnapshot({ projectId, repo }).catch(() => null),
      ),
    );
    if (projectId !== this.projectId) return;
    this.snaps = snaps.filter((s): s is RepoSnapshot => !!s);
    void summariesStore.sync(projectId, this.snaps);
    const repo = pickRepo(this.snaps);
    const graph = this.snaps.length
      ? await api.gitGraph({ projectId, repo }).catch(() => [] as GraphCommit[])
      : [];
    if (projectId !== this.projectId) return;
    this.graphRepo = repo;
    this.graph = graph;
    if (await this.clean(projectId)) await this.load(projectId);
  }

  /** Removes merged step branches and their worktrees (`autoCleanItems`); true when any went. */
  private async clean(projectId: string): Promise<boolean> {
    if (this.cleaning) return false;
    this.cleaning = true;
    let removed: string[] = [];
    try {
      for (const snap of this.snaps) {
        const items = autoCleanItems(snap, sessionsStore.list);
        if (!items.length) continue;
        const ref = { projectId, repo: snap.repo };
        const results = await api.gitCleanupRun(ref, items).catch(() => []);
        removed = removed.concat(
          results.filter((r) => r.ok).map((r) => r.branch),
        );
      }
    } finally {
      this.cleaning = false;
    }
    if (removed.length && projectId === this.projectId)
      this.cleaned = [...this.cleaned, ...removed];
    return removed.length > 0;
  }

  clear() {
    this.projectId = null;
    this.snaps = [];
    this.graph = [];
    this.graphRepo = "";
  }

  /** Snapshots of `projectId`, or none while another project is loaded. */
  of(projectId: string | null): RepoSnapshot[] {
    return projectId && projectId === this.projectId ? this.snaps : [];
  }

  /** Commits of `projectId`, or none while another project is loaded. */
  graphOf(projectId: string | null): GraphCommit[] {
    return projectId && projectId === this.projectId ? this.graph : [];
  }

  /** Submodule path ("" for main repo) owning `branchName` at `headSha`, if loaded. */
  repoOf(branchName: string, headSha: string): string {
    return (
      this.snaps.find((s) =>
        s.branches.some((b) => b.name === branchName && b.head === headSha),
      )?.repo ?? ""
    );
  }
}

export const branchesStore = new BranchesStore();
