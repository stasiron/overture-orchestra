import rawPlugins from "../../../src-tauri/resources/agent-plugins.json";
import * as api from "$lib/api/programs";
import {
  PROGRAMS,
  neededPrograms,
  updateAll,
  type ProgramUpdate,
} from "$lib/logic/programs";
import { configStore } from "$lib/stores/config.svelte";
import { localStore } from "$lib/stores/local.svelte";
import { sessionsStore } from "$lib/stores/sessions.svelte";

const DAY_MS = 24 * 60 * 60 * 1000;
const LAST_UPDATE = "programs-last-update";

/** Programs and Claude Code plugins on this computer, and their updates. */
class ProgramsStore {
  missing = $state<string[]>([]);
  updates = $state<ProgramUpdate[]>([]);
  /** `<plugin>@<marketplace>` */
  plugins = $state<string[]>([]);
  checking = $state(false);
  error = $state<string | null>(null);

  allUpdates = $derived(
    updateAll(
      this.updates,
      rawPlugins.map((p) => p.id),
      this.plugins,
    ),
  );

  /** What is installed; quick, no network. */
  async refresh() {
    const known = PROGRAMS.map((p) => p.command);
    const names = new Set([...known, ...neededPrograms(configStore.config)]);
    try {
      this.missing = await api.programsMissing([...names]);
      this.plugins = await api.pluginsInstalled();
    } catch (e) {
      this.error = String(e);
    }
  }

  /** Asks winget for newer versions (network, some seconds). */
  async checkUpdates() {
    if (this.checking) return;
    this.checking = true;
    this.error = null;
    await this.refresh();
    try {
      this.updates = await api.programsUpdates(PROGRAMS.map((p) => p.id));
    } catch (e) {
      this.error = String(e);
    }
    this.checking = false;
  }

  /** `show` = open the terminal at once; an automatic update stays in the background. */
  async run(command: string, show = true) {
    const ok = await localStore.runInTerminal(command, show);
    this.error = ok ? null : localStore.error;
    return ok;
  }

  /** Once a day when 2O starts, before any agent works (Settings → Programs). */
  async autoUpdate() {
    if (!configStore.config?.ui.autoUpdate || !configStore.projects.length)
      return;
    const last = Number(localStorage.getItem(LAST_UPDATE));
    if (Date.now() - last < DAY_MS) return;
    await this.checkUpdates();
    if (sessionsStore.list.some((s) => s.status !== "exited")) return;
    if (this.allUpdates && !(await this.run(this.allUpdates, false))) return;
    localStorage.setItem(LAST_UPDATE, String(Date.now()));
  }
}

export const programsStore = new ProgramsStore();
