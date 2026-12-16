import * as api from "$lib/api/sessions";
import { upsertSession } from "$lib/logic/sessions";
import type { SessionInfo } from "$lib/types";

function message(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}

/** Terminal sessions of this window. Each window builds its own from `sessions_list`. */
class SessionsStore {
  list = $state<SessionInfo[]>([]);
  /** Tab shown in the left (or only) panel. */
  activeId = $state<string | null>(null);
  /** Tab shown in the right panel when the dock is split. */
  splitId = $state<string | null>(null);
  error = $state<string | null>(null);

  /** Sessions the user closed: their late events must not bring the tab back. */
  private closed = new Set<string>();
  private started = false;

  async init() {
    if (this.started) return;
    this.started = true;
    await api.onSessionStatus((info) => this.apply(info));
    const all = await api.sessionsList();
    for (const info of all) this.apply(info);
    this.activeId ??= this.list[0]?.id ?? null;
  }

  /** Called with every status event; hook for notifications (step 10). */
  protected changed(_prev: SessionInfo | undefined, _next: SessionInfo) {}

  apply(info: SessionInfo) {
    if (this.closed.has(info.id)) return;
    const prev = this.list.find((s) => s.id === info.id);
    this.list = upsertSession(this.list, info);
    this.changed(prev, info);
  }

  byId(id: string | null): SessionInfo | undefined {
    return this.list.find((s) => s.id === id);
  }

  async startManual(
    projectId: string,
    agentId: string | null,
    prompt: string | null,
    cols = 120,
    rows = 30,
  ): Promise<SessionInfo | null> {
    this.error = null;
    try {
      const info = await api.sessionStartManual(
        projectId,
        agentId,
        prompt?.trim() ? prompt : null,
        cols,
        rows,
      );
      this.apply(info);
      this.activeId = info.id;
      return info;
    } catch (e) {
      this.error = message(e);
      return null;
    }
  }

  /** Ends a running program (the caller has confirmed) and removes its tab. */
  async close(id: string) {
    this.closed.add(id);
    try {
      await api.sessionKill(id);
    } catch {
      // Already gone on the Rust side; the tab still has to disappear.
    }
    const rest = this.list.filter((s) => s.id !== id);
    this.list = rest;
    if (this.activeId === id) this.activeId = rest.at(-1)?.id ?? null;
    if (this.splitId === id) this.splitId = null;
  }
}

export const sessionsStore = new SessionsStore();
export type { SessionsStore };
