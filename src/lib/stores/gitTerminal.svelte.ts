import * as api from "$lib/api/sessions";
import { type GitProject, GitRunner } from "$lib/logic/gitTerminal";
import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
import type { Project, SessionInfo, SessionStatus } from "$lib/types";

type IdleCallback = (projectId: string) => void;

function message(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}

/** One PowerShell per project, docked in the Git tab, that runs the Git buttons' commands. */
class GitTerminalStore {
  collapsed = $state(false);
  private errors = $state<Record<string, string | null>>({});
  private callbacks = new Set<IdleCallback>();
  private lastStatus: Map<string, SessionStatus> | null = null;
  private runner = new GitRunner({
    session: (projectId) => this.sessionOf(projectId),
    open: (project) => this.open(project),
    output: (id) => api.sessionSnapshot(id).catch(() => null),
    write: api.sessionWrite,
    sleep: (ms) => new Promise((done) => setTimeout(done, ms)),
    idle: (projectId) => this.emitIdle(projectId),
  });

  sessionOf(projectId: string): SessionInfo | undefined {
    return ss.list.find(
      (s) => s.projectId === projectId && ss.docked.has(s.id),
    );
  }

  /** Why the project's last command did not run. */
  errorOf(projectId: string): string | null {
    return this.errors[projectId] ?? null;
  }

  dismissError(projectId: string) {
    this.errors[projectId] = null;
  }

  /** Runs a command built by `logic/gitCommands.ts`; false = nothing was typed. */
  async run(project: Project, command: string): Promise<boolean> {
    this.collapsed = false;
    const error = await this.runner.run(project, command).catch(message);
    this.errors[project.id] = error;
    return error === null;
  }

  /** Calls back when a command in a project's Git terminal ends, also one typed by hand. */
  onIdle(cb: IdleCallback): () => void {
    this.listen();
    this.callbacks.add(cb);
    return () => this.callbacks.delete(cb);
  }

  private emitIdle(projectId: string) {
    for (const cb of this.callbacks) cb(projectId);
  }

  private listen() {
    if (this.lastStatus) return;
    const last = (this.lastStatus = new Map());
    api.onSessionStatus((info) => {
      const ended =
        last.get(info.id) === "running" && info.status !== "running";
      last.set(info.id, info.status);
      if (ended && ss.docked.has(info.id)) this.emitIdle(info.projectId);
    });
  }

  private async open(project: GitProject): Promise<string> {
    const info = await api.sessionStart({
      projectId: project.id,
      agentId: null,
      prompt: null,
      conversation: { mode: "new" },
      external: false,
      cols: 120,
      rows: 12,
    });
    if (!info) throw new Error("Could not start the Git terminal");
    const old = this.sessionOf(project.id);
    ss.dock(info);
    // A shell the human took to another folder stays open, in Terminals.
    if (old?.status === "exited") await ss.close(old.id);
    else if (old) ss.undock(old.id);
    return info.id;
  }
}

export const gitTerminalStore = new GitTerminalStore();
