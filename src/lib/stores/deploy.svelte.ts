import * as api from "$lib/api/deploy";
import * as gitApi from "$lib/api/git";
import { typeToOrchestrator } from "$lib/stores/orchestratorInput";
import type { DeployOverview } from "$lib/types";

function message(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}

/** The Deployments tab of the selected project: one repository at a time. */
class DeployStore {
  projectId = $state<string | null>(null);
  repos = $state<string[]>([]);
  repo = $state("");
  overview = $state<DeployOverview | null>(null);
  loading = $state(false);
  error = $state<string | null>(null);

  /** Opens a project on the first repository with a GitHub remote (else the project folder). */
  async open(projectId: string) {
    if (projectId === this.projectId && this.overview)
      return this.refresh(false);
    this.projectId = projectId;
    this.overview = null;
    try {
      this.repos = await gitApi.gitRepos(projectId);
      const statuses = await Promise.all(
        this.repos.map((repo) =>
          gitApi.githubStatus({ projectId, repo }).catch(() => null),
        ),
      );
      this.repo = this.repos[statuses.findIndex((s) => !!s?.remote)] ?? "";
    } catch (e) {
      this.error = message(e);
    }
    await this.refresh(false);
  }

  async chooseRepo(repo: string) {
    this.repo = repo;
    this.overview = null;
    await this.refresh(false);
  }

  async refresh(force: boolean) {
    const projectId = this.projectId;
    if (!projectId) return;
    const repo = this.repo;
    this.loading = true;
    try {
      const o = await api.deployOverview(projectId, repo, force);
      if (projectId === this.projectId && repo === this.repo) {
        this.overview = o;
        this.error = null;
      }
    } catch (e) {
      this.error = message(e);
    } finally {
      this.loading = false;
    }
  }

  /** Types `text` (one line, no Enter) into the project's orchestrator, starting it when none runs. */
  async prepareForOrchestrator(text: string) {
    if (!this.projectId) return;
    try {
      await typeToOrchestrator(this.projectId, text);
    } catch (e) {
      this.error = message(e);
    }
  }
}

export const deployStore = new DeployStore();
