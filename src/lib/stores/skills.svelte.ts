import { confirmWarning } from "$lib/api/dialog";
import { skillsOverview } from "$lib/api/skills";
import {
  copyToAllCommand,
  installCommand,
  removeCommand,
  updateCommand,
  type SkillCommand,
} from "$lib/logic/skillCommands";
import { localStore } from "$lib/stores/local.svelte";
import type { Provider } from "$lib/types";
import type { SkillInfo } from "$lib/types-skills";

function message(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}

/** Installed skills list and terminal actions for Settings → Skills. */
class SkillsStore {
  skills = $state<SkillInfo[]>([]);
  loaded = $state(false);
  loading = $state(false);
  error = $state<string | null>(null);

  async load() {
    if (this.loaded) return;
    await this.refresh();
  }

  async refresh() {
    this.loading = true;
    this.error = null;
    try {
      this.skills = await skillsOverview();
      this.loaded = true;
    } catch (e) {
      this.error = message(e);
    } finally {
      this.loading = false;
    }
  }

  async run(result: SkillCommand): Promise<boolean> {
    if (!result.ok) {
      this.error = result.error;
      return false;
    }
    return this.runCommand(result.command);
  }

  async runCommand(command: string): Promise<boolean> {
    this.error = null;
    const ok = await localStore.runInTerminal(command);
    if (!ok && localStore.error) this.error = localStore.error;
    return ok;
  }

  install = (source: string, providers: Provider[]) =>
    this.run(installCommand(source, providers));

  copy = (skill: SkillInfo, missing: Provider[]) =>
    this.run(copyToAllCommand(skill.path, missing));

  update = (skill: SkillInfo) => this.run(updateCommand(skill.name));

  async remove(skill: SkillInfo): Promise<boolean> {
    const ok = await confirmWarning(
      `Remove skill "${skill.name}"? A terminal will open so you can confirm in the skills CLI.`,
      "Remove skill",
    );
    return ok ? this.run(removeCommand(skill.name)) : false;
  }
}

export const skillsStore = new SkillsStore();
