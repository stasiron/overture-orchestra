import * as gitApi from "$lib/api/git";
import * as remoteApi from "$lib/api/gitRemote";
import { gitStore } from "$lib/stores/git.svelte";
import type { CommitInfo, DiffStat } from "$lib/types";
import type { FileDiff, RemoteOverview } from "$lib/types-git-remote";

const msg = (e: unknown) =>
  typeof e === "string" ? e : e instanceof Error ? e.message : String(e);

/** Server branches (`refs/remotes`), selected branch details, and on-demand file diffs. */
class GitRemoteStore {
  projectId = $state<string | null>(null);
  repo = $state("");
  overview = $state<RemoteOverview | null>(null);
  loading = $state(false);
  error = $state<string | null>(null);
  selected = $state<string | null>(null);
  commits = $state<CommitInfo[]>([]);
  diff = $state<DiffStat | null>(null);
  detailLoading = $state(false);
  selectedFile = $state<string | null>(null);
  fileDiff = $state<FileDiff | null>(null);
  fileDiffLoading = $state(false);
  fileDiffError = $state<string | null>(null);
  private overviewSeq = 0;
  private detailSeq = 0;
  private fileSeq = 0;

  selectedBranch = $derived(
    this.overview?.branches.find((b) => b.refName === this.selected) ?? null,
  );

  async load(projectId: string, repo: string) {
    const switched = this.projectId !== projectId || this.repo !== repo;
    this.projectId = projectId;
    this.repo = repo;
    if (switched) {
      this.overview = null;
      this.error = null;
      this.resetSelection();
    }
    const token = ++this.overviewSeq;
    this.loading = true;
    try {
      const next = await remoteApi.gitRemoteOverview({ projectId, repo });
      if (token !== this.overviewSeq) return;
      this.overview = next;
      this.error = null;
      if (this.selected) {
        if (next.branches.some((b) => b.refName === this.selected))
          void this.loadDetail(this.selected);
        else this.resetSelection();
      }
    } catch (e) {
      if (token !== this.overviewSeq) return;
      this.overview = null;
      this.error = msg(e);
    } finally {
      if (token === this.overviewSeq) this.loading = false;
    }
  }

  async select(refName: string | null) {
    if (refName !== null) void gitStore.select(null);
    this.resetSelection();
    this.selected = refName;
    if (refName) await this.loadDetail(refName);
  }

  async openFile(path: string | null) {
    this.clearFile();
    this.selectedFile = path;
    const token = ++this.fileSeq;
    const base = this.overview?.base ?? null;
    if (
      !path ||
      !this.projectId ||
      !this.selected ||
      !base ||
      base === this.selected
    )
      return;
    this.fileDiffLoading = true;
    try {
      const ref = { projectId: this.projectId, repo: this.repo };
      const res = await remoteApi.gitFileDiff(ref, this.selected, base, path);
      if (token === this.fileSeq) this.fileDiff = res;
    } catch (e) {
      if (token === this.fileSeq) this.fileDiffError = msg(e);
    } finally {
      if (token === this.fileSeq) this.fileDiffLoading = false;
    }
  }

  clear() {
    this.overviewSeq++;
    Object.assign(this, {
      projectId: null,
      repo: "",
      overview: null,
      loading: false,
      error: null,
    });
    this.resetSelection();
  }

  private clearFile() {
    this.fileSeq++;
    this.selectedFile = null;
    this.fileDiff = null;
    this.fileDiffLoading = false;
    this.fileDiffError = null;
  }

  private resetSelection() {
    this.detailSeq++;
    this.selected = null;
    this.commits = [];
    this.diff = null;
    this.detailLoading = false;
    this.clearFile();
  }

  private async loadDetail(refName: string) {
    if (!this.projectId) return;
    const ref = { projectId: this.projectId, repo: this.repo };
    const base =
      this.overview?.base && this.overview.base !== refName
        ? this.overview.base
        : null;
    const token = ++this.detailSeq;
    this.detailLoading = true;
    const [commits, diff] = await Promise.all([
      gitApi.gitBranchCommits(ref, refName, base).catch(() => []),
      base ? gitApi.gitBranchDiff(ref, refName, base).catch(() => null) : null,
    ]);
    if (token !== this.detailSeq || this.selected !== refName) return;
    this.commits = commits;
    this.diff = diff;
    this.detailLoading = false;
    if (
      this.selectedFile &&
      !diff?.files.some((f) => f.path === this.selectedFile)
    )
      this.clearFile();
  }
}

export const gitRemoteStore = new GitRemoteStore();
