import type { SessionStatus } from "$lib/types";

export type NotifyKind = "waiting" | "exited";

/**
 * Which system notification a status change deserves. Only changes of a session
 * we already knew about count (`prev` defined), and only the moment it happens.
 */
export function shouldNotify(
  prev: SessionStatus | undefined,
  next: SessionStatus,
): NotifyKind | null {
  if (prev === undefined || prev === next) return null;
  if (next === "waiting") return "waiting";
  if (next === "exited") return "exited";
  return null;
}

export function notificationText(
  kind: NotifyKind,
  project: string,
  agent: string,
): string {
  return kind === "waiting"
    ? `${project}: ${agent} is waiting for you`
    : `${project}: ${agent} finished`;
}
