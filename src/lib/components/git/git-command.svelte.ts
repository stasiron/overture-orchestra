import { needsDialog } from "$lib/logic/gitActions";
import {
  gitCommand,
  type GitAction,
  type GitInput,
} from "$lib/logic/gitCommands";
import { gitLesson, type GitLesson } from "$lib/logic/gitLessons";
import { buddyStore } from "$lib/stores/buddy.svelte";
import { configStore } from "$lib/stores/config.svelte";
import { gitTerminalStore } from "$lib/stores/gitTerminal.svelte";
import type { Project } from "$lib/types";

export const RISK_LABELS = {
  safe: "Safe",
  changes: "Changes",
  danger: "Careful",
} as const;

export const lessonRows = (lesson: GitLesson) =>
  [
    ["What it does", lesson.what],
    ["What changes", lesson.changes],
    ["How to undo", lesson.undo],
  ] as const;

export interface PendingGitCommand {
  project: Project;
  action: GitAction;
  command: string;
  lesson: GitLesson;
  onRun?: () => void;
}

/** Builds a Git command, shows the lesson dialog when needed, and runs it in the Git terminal. */
class GitCommandController {
  pending = $state<PendingGitCommand | null>(null);
  error = $state<string | null>(null);
  busy = $state(false);

  /** Builds via `gitCommand`; runs immediately when lessons are off and risk !== danger. */
  async request(
    project: Project,
    repo: string,
    action: GitAction,
    input: GitInput = {},
    onRun?: () => void,
  ): Promise<boolean> {
    this.error = null;
    const built = gitCommand(action, input, repo);
    if (!built.ok) {
      this.error = built.error;
      return false;
    }
    const lessons = configStore.config?.ui.gitLessons ?? true;
    const item: PendingGitCommand = {
      project,
      action,
      command: built.command,
      lesson: gitLesson(action),
      onRun,
    };
    if (needsDialog(action, lessons)) {
      this.pending = item;
      return true;
    }
    return this.execute(item, false);
  }

  /** Runs the command currently shown in `GitCommandDialog`. */
  async confirm(dontExplainAgain: boolean): Promise<boolean> {
    const item = this.pending;
    if (!item || this.busy) return false;
    return this.execute(item, dontExplainAgain);
  }

  cancel() {
    if (!this.busy) this.pending = null;
  }

  errorOf(projectId: string): string | null {
    return this.error ?? gitTerminalStore.errorOf(projectId);
  }

  dismissError(projectId?: string) {
    this.error = null;
    if (projectId) gitTerminalStore.dismissError(projectId);
  }

  reset() {
    this.cancel();
    this.error = null;
  }

  private async execute(
    item: PendingGitCommand,
    dontExplainAgain: boolean,
  ): Promise<boolean> {
    this.busy = true;
    try {
      if (dontExplainAgain && configStore.config?.ui.gitLessons) {
        const cfg = configStore.config;
        await configStore
          .save({ ...cfg, ui: { ...cfg.ui, gitLessons: false } })
          .catch((e) => {
            this.error = e instanceof Error ? e.message : String(e);
          });
      }
      this.pending = null;
      const ok = await gitTerminalStore.run(item.project, item.command);
      if (ok) item.onRun?.();
      if (ok)
        buddyStore.emit({
          name: `git.${item.action}`,
          projectId: item.project.id,
          anchor: "tab.git",
        });
      return ok;
    } finally {
      this.busy = false;
    }
  }
}

export const gitCommandUi = new GitCommandController();
