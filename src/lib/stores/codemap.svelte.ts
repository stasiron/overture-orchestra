import { codemapPrepare, codemapStatus } from "$lib/api/codemap";
import { sessionStart } from "$lib/api/sessions";
import { viewerSessionAlive, waitForViewer } from "$lib/logic/codemap";
import { sessionsStore } from "$lib/stores/sessions.svelte";
import type { SessionInfo } from "$lib/types";
import type { MapStatus } from "$lib/types-codemap";

export type ViewerPhase = "idle" | "starting" | "ready" | "error";

export interface ProjectMapState {
  status: MapStatus | null;
  loading: boolean;
  statusError: string | null;
  phase: ViewerPhase;
  url: string | null;
  sessionId: string | null;
  viewerError: string | null;
}

const VIEWER_IDLE = {
  phase: "idle" as ViewerPhase,
  url: null as string | null,
  sessionId: null as string | null,
  viewerError: null as string | null,
};

const EMPTY: ProjectMapState = {
  status: null,
  loading: false,
  statusError: null,
  ...VIEWER_IDLE,
};

const TIMEOUT_ERROR =
  "The map viewer did not respond within 60 seconds. Check its terminal or open it in the browser.";

function message(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}

/** Per-project code map status and local viewer lifecycle. */
class CodemapStore {
  private byProject = $state<Record<string, ProjectMapState>>({});
  private runSeq = new Map<string, number>();
  private statusSeq = new Map<string, number>();

  stateOf(projectId: string): ProjectMapState {
    return this.byProject[projectId] ?? EMPTY;
  }

  private patch(projectId: string, diff: Partial<ProjectMapState>) {
    const prev = this.byProject[projectId] ?? EMPTY;
    this.byProject = { ...this.byProject, [projectId]: { ...prev, ...diff } };
  }

  async loadStatus(projectId: string) {
    const seq = (this.statusSeq.get(projectId) ?? 0) + 1;
    this.statusSeq.set(projectId, seq);
    this.patch(projectId, { loading: true, statusError: null });
    try {
      const status = await codemapStatus(projectId);
      if (this.statusSeq.get(projectId) !== seq) return;
      this.patch(projectId, { status, loading: false, statusError: null });
    } catch (e) {
      if (this.statusSeq.get(projectId) !== seq) return;
      this.patch(projectId, { loading: false, statusError: message(e) });
    }
  }

  /** Prepares a local viewer, starts it in a 2O terminal and waits up to 60 s. */
  async open(projectId: string) {
    const cur = this.stateOf(projectId);
    if (cur.phase === "starting") return;
    if (
      cur.phase === "ready" &&
      viewerSessionAlive(sessionsStore.list, cur.sessionId)
    )
      return;

    const seq = (this.runSeq.get(projectId) ?? 0) + 1;
    this.runSeq.set(projectId, seq);
    this.patch(projectId, { ...VIEWER_IDLE, phase: "starting" });

    try {
      const viewer = await codemapPrepare(projectId);
      if (this.runSeq.get(projectId) !== seq) return;
      const info = await sessionStart({
        projectId,
        agentId: null,
        prompt: null,
        conversation: { mode: "new" },
        external: false,
        cols: 120,
        rows: 30,
      });
      if (!info) {
        this.patch(projectId, {
          phase: "error",
          viewerError: "Could not start the viewer terminal.",
        });
        return;
      }
      sessionsStore.adopt(info, `${viewer.command}\r`);
      this.patch(projectId, { url: viewer.url, sessionId: info.id });
      const outcome = await waitForViewer(viewer.url, {
        isAlive: () =>
          this.runSeq.get(projectId) === seq &&
          viewerSessionAlive(sessionsStore.list, info.id),
      });
      if (this.runSeq.get(projectId) !== seq) return;
      if (outcome.ok)
        this.patch(projectId, { phase: "ready", viewerError: null });
      else if (outcome.reason === "closed") this.resetViewer(projectId);
      else
        this.patch(projectId, { phase: "error", viewerError: TIMEOUT_ERROR });
    } catch (e) {
      if (this.runSeq.get(projectId) !== seq) return;
      this.patch(projectId, { phase: "error", viewerError: message(e) });
    }
  }

  markIframeError(projectId: string) {
    if (this.stateOf(projectId).phase !== "ready") return;
    this.patch(projectId, {
      phase: "error",
      viewerError: "Could not display the map inside 2O.",
    });
  }

  resetViewer(projectId: string) {
    this.runSeq.set(projectId, (this.runSeq.get(projectId) ?? 0) + 1);
    this.patch(projectId, VIEWER_IDLE);
  }

  /** Returns any project whose viewer terminal closed or exited back to "Open map". */
  syncSessions(sessions: SessionInfo[]) {
    for (const [projectId, state] of Object.entries(this.byProject)) {
      if (state.sessionId && !viewerSessionAlive(sessions, state.sessionId)) {
        this.resetViewer(projectId);
      }
    }
  }
}

export const codemapStore = new CodemapStore();
