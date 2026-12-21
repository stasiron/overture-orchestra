import * as api from "$lib/api/git";
import { pickRepo } from "$lib/logic/repos";
import { summariesStore } from "$lib/stores/summaries.svelte";
import type {
  CommitInfo,
  DiffStat,
  GitHubStatus,
  GraphCommit,
  MergedInfo,
  PrInfo,
  RepoSnapshot,
} from "$lib/types";

function message(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}

/** The Git tab of the selected project: one repository at a time. */
class GitStore {
  projectId = $state<string | null>(null);
  repos = $state<string[]>([]);
  repo = $state("");
  snapshot = $state<RepoSnapshot | null>(null);
  graph = $state<GraphCommit[]>([]);
  mode = $state<"graph" | "list">("graph");
  prs = $state<PrInfo[]>([]);
  prWarning = $state<string | null>(null);
  github = $state<GitHubStatus | null>(null);
  selected = $state<string | null>(null);
  commits = $state<CommitInfo[]>([]);
  diff = $state<DiffStat | null>(null);
  merged = $state<MergedInfo | null>(null);
  loading = $state(false);
  error = $state<string | null>(null);

  private get ref() {
    return { projectId: this.projectId ?? "", repo: this.repo };
  }

  /** Opens a project: lists its repositories and picks the one with step branches. */
  async open(projectId: string) {
    if (projectId === this.projectId && this.snapshot) return this.refresh();
    this.projectId = projectId;
    this.snapshot = null;
    this.selected = null;
    try {
      this.repos = await api.gitRepos(projectId);
      const snaps = await Promise.all(
        this.repos.map((repo) =>
          api.gitSnapshot({ projectId, repo }).catch(() => null),
        ),
      );
      this.repo = pickRepo(snaps.filter((s): s is RepoSnapshot => !!s));
      this.snapshot = snaps.find((s) => s?.repo === this.repo) ?? null;
      this.error = null;
    } catch (e) {
      this.error = message(e);
    }
    await this.refresh();
  }

  async chooseRepo(repo: string) {
    this.repo = repo;
    this.snapshot = null;
    this.graph = [];
    this.github = null;
    this.selected = null;
    await this.refresh();
  }

  async refresh(withPrs = false, githubEnabled = false) {
    if (!this.projectId) return;
    this.loading = true;
    const ref = this.ref;
    try {
      const [snap, graph] = await Promise.all([
        api.gitSnapshot(ref),
        api.gitGraph(ref).catch(() => []),
      ]);
      if (ref.projectId !== this.projectId || ref.repo !== this.repo) return;
      this.snapshot = snap;
      this.graph = graph;
      this.error = null;
      void summariesStore.sync(ref.projectId, [snap]);
      if (this.selected) await this.loadBranch(this.selected);
    } catch (e) {
      this.error = message(e);
    } finally {
      this.loading = false;
    }
    if (withPrs) await this.loadPrs(githubEnabled);
  }

  /** GitHub connection first; pull requests only when connected. */
  async loadPrs(githubEnabled: boolean) {
    const ref = this.ref;
    this.github = await api.githubStatus(ref).catch(() => null);
    if (!githubEnabled || this.github?.state !== "connected") {
      this.prs = [];
      this.prWarning = null;
      return;
    }
    try {
      this.prs = await api.githubPrs(this.ref);
      this.prWarning = null;
    } catch (e) {
      this.prs = [];
      this.prWarning = message(e);
    }
  }

  async select(name: string | null) {
    this.selected = name;
    this.commits = [];
    this.diff = null;
    this.merged = null;
    if (name) await this.loadBranch(name);
  }

  private async loadBranch(name: string) {
    const b = this.snapshot?.branches.find((x) => x.name === name);
    if (!b) return;
    const ref = this.ref;
    const merged = b.mergedIntoBase && b.base;
    const [commits, diff, info] = await Promise.all([
      api.gitBranchCommits(ref, name, b.base).catch(() => []),
      b.base && !merged
        ? api.gitBranchDiff(ref, name, b.base).catch(() => null)
        : null,
      merged ? api.gitBranchMerged(ref, name, merged).catch(() => null) : null,
    ]);
    if (this.selected !== name) return;
    this.commits = commits;
    this.diff = diff;
    this.merged = info;
  }
}

export const gitStore = new GitStore();
