import { pickFolder } from "$lib/api/dialog";
import { projectCloneTarget } from "$lib/api/gitWork";
import { suggestCloneName } from "$lib/logic/cloneName";
import { gitCommand } from "$lib/logic/gitCommands";
import { buddyStore } from "$lib/stores/buddy.svelte";
import { configStore } from "$lib/stores/config.svelte";
import { gitTerminalStore } from "$lib/stores/gitTerminal.svelte";
import { plansStore } from "$lib/stores/plans.svelte";
import type { Project } from "$lib/types";

function message(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}

/** State for the "Clone from address…" dialog and remembering URLs for retry. */
class CloneDialogController {
  open = $state(false);
  url = $state("");
  name = $state("");
  parent = $state("");
  busy = $state(false);
  error = $state<string | null>(null);
  private nameEdited = false;
  private lastUrls = $state<Record<string, string>>({});

  command = $derived(
    this.url.trim() ? gitCommand("clone", { url: this.url }, "") : null,
  );
  preview = $derived(
    this.command?.ok ? this.command.command : "git clone '<address>' .",
  );
  shownError = $derived(
    this.error ??
      (this.command && !this.command.ok ? this.command.error : null),
  );
  canSubmit = $derived(
    !this.busy &&
      !!this.command?.ok &&
      this.name.trim() !== "" &&
      this.parent.trim() !== "",
  );

  urlOf(projectId: string): string {
    return this.lastUrls[projectId] ?? "";
  }

  show() {
    this.url = "";
    this.name = "";
    this.nameEdited = false;
    this.error = null;
    this.open = true;
  }

  close() {
    if (!this.busy) this.open = false;
  }

  setUrl(value: string) {
    this.url = value;
    this.error = null;
    if (!this.nameEdited) this.name = suggestCloneName(value);
  }

  setName(value: string) {
    this.name = value;
    this.nameEdited = value.trim() !== "";
    this.error = null;
  }

  async pickParent() {
    const folder = await pickFolder();
    if (!folder) return;
    this.parent = folder;
    this.error = null;
  }

  /** Validates the URL via `gitCommand` BEFORE creating the folder. */
  async submit(): Promise<boolean> {
    if (this.busy) return false;
    const built = gitCommand("clone", { url: this.url }, "");
    if (!built.ok) {
      this.error = built.error;
      return false;
    }
    const name = this.name.trim();
    const parent = this.parent.trim();
    if (!name) {
      this.error = "Enter a folder name";
      return false;
    }
    if (!parent) {
      this.error = "Choose a parent folder";
      return false;
    }
    this.busy = true;
    this.error = null;
    try {
      const project = await projectCloneTarget(parent, name);
      this.lastUrls[project.id] = this.url.trim();
      await configStore.load();
      configStore.select(project.id);
      plansStore.view = "git";
      this.open = false;
      void this.run(project, built.command);
      return true;
    } catch (e) {
      this.error = message(e);
      return false;
    } finally {
      this.busy = false;
    }
  }

  private async run(project: Project, command: string): Promise<boolean> {
    const ok = await gitTerminalStore.run(project, command);
    if (ok) buddyStore.gitRan("clone", project.id);
    return ok;
  }

  /** Retries `git clone` in an existing project's Git terminal. */
  async retry(project: Project, url: string): Promise<string | null> {
    const built = gitCommand("clone", { url }, "");
    if (!built.ok) return built.error;
    this.lastUrls[project.id] = url.trim();
    const ok = await this.run(project, built.command);
    return ok ? null : (gitTerminalStore.errorOf(project.id) ?? "Clone failed");
  }
}

export const cloneDialog = new CloneDialogController();
