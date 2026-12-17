import * as api from "$lib/api/git";
import type { RepoSnapshot } from "$lib/types";

/** Branch snapshots of the selected project's repositories, shared by the mini Git and the board. */
class BranchesStore {
  projectId = $state<string | null>(null);
  snaps = $state<RepoSnapshot[]>([]);

  async load(projectId: string) {
    if (projectId !== this.projectId) {
      this.projectId = projectId;
      this.snaps = [];
    }
    const repos = await api.gitRepos(projectId).catch(() => [] as string[]);
    const snaps = await Promise.all(
      repos.map((repo) =>
        api.gitSnapshot({ projectId, repo }).catch(() => null),
      ),
    );
    if (projectId === this.projectId)
      this.snaps = snaps.filter((s): s is RepoSnapshot => !!s);
  }

  clear() {
    this.projectId = null;
    this.snaps = [];
  }

  /** Snapshots of `projectId`, or none while another project is loaded. */
  of(projectId: string | null): RepoSnapshot[] {
    return projectId && projectId === this.projectId ? this.snaps : [];
  }
}

export const branchesStore = new BranchesStore();
