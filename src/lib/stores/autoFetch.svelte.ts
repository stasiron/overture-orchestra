import { gitRepos } from "$lib/api/git";
import { gitFetch } from "$lib/api/gitRemote";
import { MAX_FETCH_FAILURES, shouldAutoFetch } from "$lib/logic/autoFetch";
import type { Project } from "$lib/types";

const TICK_MS = 30_000;

interface ProjectFetchState {
  lastAttemptMs: number | null;
  lastFetchMs: number | null;
  failures: number;
  error: string | null;
}

const EMPTY: ProjectFetchState = {
  lastAttemptMs: null,
  lastFetchMs: null,
  failures: 0,
  error: null,
};

const msg = (e: unknown) =>
  typeof e === "string" ? e : e instanceof Error ? e.message : String(e);

const isVisible = () => typeof document === "undefined" || !document.hidden;

/** Automatic background `git fetch` for the selected project: on open and every 5 minutes. */
class AutoFetchStore {
  fetchingProjectId = $state<string | null>(null);
  now = $state(Date.now());
  private byProject = $state<Record<string, ProjectFetchState>>({});
  private active: Project | null = null;
  private listeners = new Set<(projectId: string) => void>();

  start(): () => void {
    const onTick = () => ((this.now = Date.now()), void this.tick());
    const onVis = () => isVisible() && onTick();
    const timer = setInterval(onTick, TICK_MS);
    if (typeof document !== "undefined")
      document.addEventListener("visibilitychange", onVis);
    return () => {
      clearInterval(timer);
      if (typeof document !== "undefined")
        document.removeEventListener("visibilitychange", onVis);
    };
  }

  setProject(project: Project | null) {
    this.active = project;
    if (project) void this.tick();
  }

  onFetched(cb: (projectId: string) => void): () => void {
    this.listeners.add(cb);
    return () => this.listeners.delete(cb);
  }

  /** Clicking Fetch clears any error pause and pushes the next automatic run back 5 minutes. */
  onManualFetch(projectId: string) {
    const prev = this.byProject[projectId] ?? EMPTY;
    const now = Date.now();
    this.byProject[projectId] = {
      ...prev,
      lastAttemptMs: now,
      failures: 0,
      error: null,
    };
    this.now = now;
  }

  stateOf(projectId: string) {
    const st = this.byProject[projectId] ?? EMPTY;
    return {
      fetching: this.fetchingProjectId === projectId,
      error: st.error,
      paused: st.failures >= MAX_FETCH_FAILURES,
      lastFetchMs: st.lastFetchMs,
      now: this.now,
    };
  }

  async tick() {
    const p = this.active;
    const st = p ? (this.byProject[p.id] ?? EMPTY) : EMPTY;
    if (
      !p ||
      !shouldAutoFetch({
        hasProject: true,
        autoFetch: p.autoFetch,
        visible: isVisible(),
        running: this.fetchingProjectId !== null,
        failures: st.failures,
        lastAttemptMs: st.lastAttemptMs,
        now: Date.now(),
      })
    )
      return;
    await this.fetchProject(p);
  }

  private async fetchProject(project: Project) {
    this.fetchingProjectId = project.id;
    let anyOk = false;
    let firstError: string | null = null;
    try {
      for (const repo of await gitRepos(project.id)) {
        if (this.active?.id !== project.id || !this.active.autoFetch) break;
        try {
          await gitFetch({ projectId: project.id, repo });
          anyOk = true;
        } catch (e) {
          firstError ??= msg(e);
        }
      }
    } catch (e) {
      firstError = msg(e);
    } finally {
      this.finish(project.id, anyOk, firstError);
    }
    if (anyOk) for (const cb of this.listeners) cb(project.id);
    if (this.active && this.active.id !== project.id) void this.tick();
  }

  private finish(projectId: string, anyOk: boolean, error: string | null) {
    const now = Date.now();
    const prev = this.byProject[projectId] ?? EMPTY;
    if (error !== null) {
      this.byProject[projectId] = {
        lastAttemptMs: now,
        lastFetchMs: anyOk ? now : prev.lastFetchMs,
        failures: prev.failures + 1,
        error,
      };
    } else if (anyOk) {
      this.byProject[projectId] = {
        lastAttemptMs: now,
        lastFetchMs: now,
        failures: 0,
        error: null,
      };
    }
    this.fetchingProjectId = null;
    this.now = now;
  }
}

export const autoFetchStore = new AutoFetchStore();
