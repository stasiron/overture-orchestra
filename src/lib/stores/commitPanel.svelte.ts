import { keepCommit, type CommitSelection } from "$lib/logic/commitSummary";
import { gitStore } from "$lib/stores/git.svelte";
import { gitRemoteStore } from "$lib/stores/gitRemote.svelte";
import { summariesStore } from "$lib/stores/summaries.svelte";

/** The commit open in the Git tab; it replaces the branch panels. */
class CommitPanelStore {
  selected = $state<CommitSelection | null>(null);
  commit = $derived(
    gitStore.graph.find((c) => c.hash === this.selected?.hash) ?? null,
  );

  /** Opens a commit of the current repository and loads its cached summary. */
  show(hash: string) {
    const { projectId, repo } = gitStore;
    if (!projectId) return;
    void gitStore.select(null);
    void gitRemoteStore.select(null);
    this.selected = { projectId, repo, hash };
    void summariesStore.loadCommit(this.selected);
  }

  toggle(hash: string) {
    if (this.selected?.hash === hash) this.close();
    else this.show(hash);
  }

  close() {
    this.selected = null;
  }

  /** Closes the panel once it no longer fits what the Git tab shows. */
  prune() {
    if (!this.selected) return;
    const keep = keepCommit(this.selected, {
      projectId: gitStore.projectId,
      repo: gitStore.repo,
      graph: gitStore.graph,
      branchSelected: !!(gitStore.selected || gitRemoteStore.selected),
    });
    if (!keep) this.close();
  }
}

export const commitPanel = new CommitPanelStore();
