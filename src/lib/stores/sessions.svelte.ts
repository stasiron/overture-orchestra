import { notify } from "$lib/api/notify";
import * as api from "$lib/api/sessions";
import { notificationText, shouldNotify } from "$lib/logic/notify";
import { upsertSession } from "$lib/logic/sessions";
import * as tidy from "$lib/logic/terminalsTidy";
import { readyForText } from "$lib/logic/typing";
import { configStore } from "$lib/stores/config.svelte";
import type { SessionInfo, StartRequest } from "$lib/types";

function message(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}

export type Scope = "project" | "all";

/** Terminal sessions shown in the workspace. */
class SessionsStore {
  list = $state<SessionInfo[]>([]);
  /** Terminal shown alone over the whole workspace (Focus), or null for the grid. */
  maximizedId = $state<string | null>(null);
  scope = $state<Scope>("project");
  /** Terminal that gets keyboard focus (the newest one). */
  private _focusId = $state<string | null>(null);
  /** Session ids hidden by "Hide idle" (still open, not shown in the grid). */
  hidden = $state<Set<string>>(new Set());
  error = $state<string | null>(null);
  notifications = true;
  get focusId(): string | null {
    return this._focusId;
  }
  set focusId(id: string | null) {
    this._focusId = id;
    if (id) this.unhide([id]);
  }
  private closed = new Set<string>();
  private pending = new Map<string, string>();
  private started = false;

  async init() {
    if (this.started) return;
    this.started = true;
    await api.onSessionStatus((info) => this.apply(info));
    for (const info of await api.sessionsList()) this.apply(info);
  }

  private changed(prev: SessionInfo | undefined, next: SessionInfo) {
    const kind = shouldNotify(prev?.status, next.status);
    if (!kind || !this.notifications) return;
    const name =
      configStore.config?.projects.find((p) => p.id === next.projectId)?.name ??
      "2O";
    notify(notificationText(kind, name, next.title)).catch(() => {});
  }

  apply(info: SessionInfo) {
    if (this.closed.has(info.id)) return;
    const prev = this.list.find((s) => s.id === info.id);
    this.list = upsertSession(this.list, info);
    if (tidy.shouldUnhide(info)) this.unhide([info.id]);
    this.changed(prev, info);
    const text = this.pending.get(info.id);
    if (!text || info.status === "running") return;
    this.pending.delete(info.id);
    if (info.status === "waiting") this.typeIfReady(info.id, text);
  }

  private async typeIfReady(id: string, text: string) {
    const out = await api.sessionSnapshot(id).catch(() => null);
    if (out !== null && !readyForText(out)) this.pending.set(id, text);
    else await api.sessionWrite(id, text).catch(() => {});
  }

  /** Shows a session started elsewhere and types `text` into it when it is ready; the human sends it. */
  adopt(info: SessionInfo, text: string) {
    this.pending.set(info.id, text);
    this.apply(info);
    this.maximizedId = null;
    this.focusId = info.id;
  }

  byId(id: string | null): SessionInfo | undefined {
    return this.list.find((s) => s.id === id);
  }
  scoped(projectId: string | null): SessionInfo[] {
    return this.scope === "all"
      ? this.list
      : this.list.filter((s) => s.projectId === projectId);
  }
  visible(projectId: string | null): SessionInfo[] {
    return tidy.visibleSessions(this.scoped(projectId), this.hidden);
  }
  hide(ids: string[]) {
    this.hidden = tidy.addHidden(this.hidden, ids);
    if (this.maximizedId && this.hidden.has(this.maximizedId))
      this.maximizedId = null;
  }
  unhide(ids: string[]) {
    this.hidden = tidy.removeHidden(this.hidden, ids);
  }
  toggleMaximize(id: string) {
    this.maximizedId = this.maximizedId === id ? null : id;
  }

  /** Starts a session; one started in 2O appears in the grid at once. */
  async start(req: StartRequest): Promise<boolean> {
    this.error = null;
    try {
      const info = await api.sessionStart(req);
      if (info) {
        this.apply(info);
        this.maximizedId = null;
        this.focusId = info.id;
      }
      return true;
    } catch (e) {
      this.error = message(e);
      return false;
    }
  }
  async popOut(id: string) {
    this.error = null;
    this.closed.add(id);
    try {
      await api.sessionPopOut(id);
      this.forget(id);
    } catch (e) {
      this.closed.delete(id);
      this.error = message(e);
    }
  }
  async close(id: string) {
    this.closed.add(id);
    await api.sessionKill(id).catch(() => {});
    this.forget(id);
  }
  forget(id: string) {
    this.closed.add(id);
    this.unhide([id]);
    this.list = this.list.filter((s) => s.id !== id);
    if (this.maximizedId === id) this.maximizedId = null;
  }
}

export const sessionsStore = new SessionsStore();
