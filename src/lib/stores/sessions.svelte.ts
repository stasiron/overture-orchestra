import { notify } from "$lib/api/notify";
import * as api from "$lib/api/sessions";
import { notificationText, shouldNotify } from "$lib/logic/notify";
import { upsertSession } from "$lib/logic/sessions";
import { configStore } from "$lib/stores/config.svelte";
import type { SessionInfo, StartRequest } from "$lib/types";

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
  split = $state(false);
  /** Panel that the next clicked tab goes to (0 left, 1 right). */
  focusPanel = $state<0 | 1>(0);
  collapsed = $state(false);
  /** Only the main window notifies, so a detached window does not double them. */
  notifications = true;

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

  private changed(prev: SessionInfo | undefined, next: SessionInfo) {
    const kind = shouldNotify(prev?.status, next.status);
    if (!kind || !this.notifications) return;
    const project =
      configStore.config?.projects.find((p) => p.id === next.projectId)?.name ??
      "2O";
    notify(notificationText(kind, project, next.title)).catch(() => {});
  }

  apply(info: SessionInfo) {
    if (this.closed.has(info.id)) return;
    const prev = this.list.find((s) => s.id === info.id);
    this.list = upsertSession(this.list, info);
    this.changed(prev, info);
  }

  /** Shows the session in the focused panel and opens the dock. */
  show(id: string) {
    if (this.split && this.focusPanel === 1) this.splitId = id;
    else this.activeId = id;
    this.collapsed = false;
  }

  toggleSplit() {
    this.split = !this.split;
    if (this.split && !this.splitId) {
      this.splitId = this.list.find((s) => s.id !== this.activeId)?.id ?? null;
    }
    if (!this.split) this.focusPanel = 0;
  }

  byId(id: string | null): SessionInfo | undefined {
    return this.list.find((s) => s.id === id);
  }

  /** Starts a session; in-2O sessions are shown at once. */
  async start(req: StartRequest): Promise<boolean> {
    this.error = null;
    try {
      const info = await api.sessionStart(req);
      if (info) {
        this.apply(info);
        this.show(info.id);
      }
      return true;
    } catch (e) {
      this.error = message(e);
      return false;
    }
  }

  /** Moves the conversation to Windows Terminal; the card here disappears. */
  async popOut(id: string) {
    this.error = null;
    try {
      this.closed.add(id);
      await api.sessionPopOut(id);
      this.forget(id);
    } catch (e) {
      this.closed.delete(id);
      this.error = message(e);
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
    this.forget(id);
  }

  private forget(id: string) {
    const rest = this.list.filter((s) => s.id !== id);
    this.list = rest;
    if (this.activeId === id) this.activeId = rest.at(-1)?.id ?? null;
    if (this.splitId === id) this.splitId = null;
  }
}

export const sessionsStore = new SessionsStore();
export type { SessionsStore };
