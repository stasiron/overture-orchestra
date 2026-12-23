import * as api from "$lib/api/local";
import { sessionStart } from "$lib/api/sessions";
import { branchesStore } from "$lib/stores/branches.svelte";
import { configStore } from "$lib/stores/config.svelte";
import { plansStore } from "$lib/stores/plans.svelte";
import { sessionsStore } from "$lib/stores/sessions.svelte";
import { summariesStore } from "$lib/stores/summaries.svelte";
import type { Hardware, LocalModelConfig, LocalModels } from "$lib/types";

function message(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}

/** Hardware info, Ollama state, model catalog and terminal actions for Local model settings. */
class LocalStore {
  hardware = $state<Hardware | null>(null);
  models = $state<LocalModels | null>(null);
  loading = $state(false);
  error = $state<string | null>(null);

  /** Re-reads hardware (if missing), Ollama version and downloaded models, then reloads config
   *  because `local_models` may add or remove the `local-coder` agent profile. */
  async refresh() {
    this.loading = true;
    this.error = null;
    try {
      const [hw, models] = await Promise.all([
        this.hardware ? Promise.resolve(this.hardware) : api.hardwareInfo(),
        api.localModels(),
      ]);
      this.hardware = hw;
      this.models = models;
      await configStore.load();
    } catch (e) {
      this.error = message(e);
    } finally {
      this.loading = false;
    }
  }

  async saveConfig(next: LocalModelConfig) {
    if (!configStore.config) return;
    this.error = null;
    await configStore.save({ ...configStore.config, localModel: next });
    try {
      this.models = await api.localModels();
      await configStore.load();
      if (next.enabled && next.summaryModel && branchesStore.projectId) {
        void summariesStore.sync(branchesStore.projectId, branchesStore.snaps);
      }
    } catch (e) {
      this.error = message(e);
    }
  }

  /** Opens a PowerShell session in 2O and runs `command` once the prompt is ready.
   *  `show = false` leaves the current screen as it is. */
  async runInTerminal(command: string, show = true): Promise<boolean> {
    this.error = null;
    const projectId = configStore.selected?.id ?? configStore.projects[0]?.id;
    if (!projectId) {
      this.error = "Add a project first to open a terminal.";
      return false;
    }
    try {
      const info = await sessionStart({
        projectId,
        agentId: null,
        prompt: null,
        conversation: { mode: "new" },
        external: false,
        cols: 120,
        rows: 30,
      });
      if (!info) return false;
      sessionsStore.adopt(info, `${command}\r`);
      if (show) {
        configStore.select(projectId);
        plansStore.view = "terminals";
      }
      return true;
    } catch (e) {
      this.error = message(e);
      return false;
    }
  }
}

export const localStore = new LocalStore();
