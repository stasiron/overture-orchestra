// What happened in 2O (contract, point 3), found by comparing two readings.
import { visibleView, type TabId } from "./projectAi";
import type { OpenSession, SessionInfo } from "$lib/types";
import type { WorkStatus } from "$lib/types-git-work";
import type { LearnEvent } from "$lib/types-learning";

/** The journal entry this new session reopens, if any. */
function reopened(s: SessionInfo, pending: OpenSession[]) {
  // shortcut: without a conversation id (agy), the same agent started by hand in the same
  // folder also matches; a `restored` flag from Rust would end the guessing.
  return pending.find(
    (p) =>
      p.projectId === s.projectId &&
      p.agentId === s.agentId &&
      p.cwd === s.cwd &&
      p.title === s.title &&
      (!p.conversationId ||
        !s.conversationId ||
        p.conversationId === s.conversationId),
  );
}

/** `sinceMs`: sessions older than this were there before and never "start". */
export function sessionEvents(
  before: SessionInfo[],
  now: SessionInfo[],
  sinceMs: number,
  pending: OpenSession[],
): { events: LearnEvent[]; pending: OpenSession[] } {
  const events: LearnEvent[] = [];
  let left = pending;
  for (const s of now) {
    const old = before.find((b) => b.id === s.id);
    if (!s.agentId || (!old && s.startedAtMs < sinceMs)) continue;
    const emit = (name: string) =>
      events.push({
        name,
        projectId: s.projectId,
        anchor: `session.${s.id}`,
      });
    if (!old) {
      const entry = reopened(s, left);
      if (entry) left = left.filter((p) => p !== entry);
      else emit("agent.started");
    }
    if (s.status === (old?.status ?? "running")) continue;
    if (s.status === "waiting") emit("agent.waiting");
    if (s.status === "exited")
      emit(s.exitCode === 0 ? "agent.finished" : "agent.failed");
  }
  return { events, pending: left };
}

export function isSecretFile(path: string): boolean {
  const name = path.slice(path.lastIndexOf("/") + 1).toLowerCase();
  if (name === ".env.example") return false;
  return /^(\.env(\..*)?|.*\.(pem|key)|credentials\.json)$/.test(name);
}

/** What the last reading of one repository already held. */
export interface GitSeen {
  conflict: boolean;
  secrets: string[];
}

export function gitEvents(
  seen: GitSeen | undefined,
  status: WorkStatus,
  projectId: string,
): { events: LearnEvent[]; seen: GitSeen } {
  const next: GitSeen = {
    conflict: status.files.some((f) => f.conflicted),
    secrets: status.files.map((f) => f.path).filter(isSecretFile),
  };
  const names: string[] = [];
  if (next.secrets.some((p) => !seen?.secrets.includes(p)))
    names.push("git.secret-file");
  if (next.conflict && !seen?.conflict) names.push("git.conflict");
  return {
    events: names.map((name) => ({ name, projectId, anchor: "tab.git" })),
    seen: next,
  };
}

/** The view on screen; null when it has no event. */
export function viewEvent(
  view: "project" | "settings" | "now" | "skills" | "learn",
  tab: TabId,
  project: { id: string; hideAi: boolean } | null,
): LearnEvent | null {
  if (view === "settings" || view === "now" || view === "skills")
    return { name: `screen.${view}`, projectId: null, anchor: null };
  if (view !== "project" || !project) return null;
  const name = `tab.${visibleView(tab, project.hideAi)}`;
  return { name, projectId: project.id, anchor: name };
}
