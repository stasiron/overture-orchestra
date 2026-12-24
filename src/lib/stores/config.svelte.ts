import * as api from "$lib/api/config";
import { pickFolder } from "$lib/api/dialog";
import { notGitNotice, sortProjects } from "$lib/logic/projects";
import type { AppConfig, Project } from "$lib/types";

export type MainView = "project" | "settings" | "now" | "skills" | "learn";
export type SettingsTab =
  | "general"
  | "programs"
  | "local"
  | "projects"
  | "agents"
  | "orchestrator"
  | "learning";
export type Notice = { kind: "error" | "info"; text: string };

function message(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}

class ConfigStore {
  config = $state<AppConfig | null>(null);
  warnings = $state<string[]>([]);
  selectedId = $state<string | null>(null);
  view = $state<MainView>("project");
  settingsTab = $state<SettingsTab>("general");
  loadError = $state<string | null>(null);
  notice = $state<Notice | null>(null);

  projects = $derived(sortProjects(this.config?.projects ?? []));
  selected = $derived(
    this.projects.find((p) => p.id === this.selectedId) ?? null,
  );

  async load() {
    try {
      this.config = await api.configGet();
      this.warnings = await api.configWarnings();
      if (!this.selected) this.selectedId = this.projects[0]?.id ?? null;
    } catch (e) {
      this.loadError = message(e);
    }
  }

  select(id: string) {
    this.selectedId = id;
    this.view = "project";
  }

  dismissWarnings() {
    this.warnings = [];
  }

  openSettings(tab?: SettingsTab) {
    this.settingsTab = tab ?? "general";
    this.view = "settings";
  }

  openNow() {
    this.view = "now";
  }

  openSkills() {
    this.view = "skills";
  }

  openLearn() {
    this.view = "learn";
  }

  /** Folder picker → add project; result or failure goes to `notice`. */
  async pickAndAddProject() {
    this.notice = null;
    const path = await pickFolder();
    if (!path) return;
    try {
      const check = await api.projectCheck(path);
      const p = await this.addProject(path);
      if (this.view === "project") this.selectedId = p.id;
      if (!check.isGitRepo)
        this.notice = { kind: "info", text: notGitNotice(p.name) };
    } catch (e) {
      this.notice = { kind: "error", text: message(e) };
    }
  }

  /** Each mutation throws a user-facing message on failure. */
  async save(cfg: AppConfig) {
    await this.run(() => api.configSave(cfg));
  }

  async addProject(path: string): Promise<Project> {
    const p = await this.run(() => api.projectAdd(path));
    this.selectedId ??= p.id;
    return p;
  }

  async updateProject(project: Project) {
    await this.run(() => api.projectUpdate(project));
  }

  async removeProject(id: string) {
    await this.run(() => api.projectRemove(id));
    if (this.selectedId === id) this.selectedId = this.projects[0]?.id ?? null;
  }

  private async run<T>(op: () => Promise<T>): Promise<T> {
    try {
      const out = await op();
      this.config = await api.configGet();
      return out;
    } catch (e) {
      throw new Error(message(e));
    }
  }
}

export const configStore = new ConfigStore();
