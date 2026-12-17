import type { SessionInfo } from "$lib/types";

export const HOLD_MESSAGE =
  "The orchestrator is still working; wait until it finishes";

/** Why no step may start now: the project's orchestrator is `running`; null = free. */
export function runHold(
  sessions: SessionInfo[],
  projectId: string | null,
): string | null {
  const busy = sessions.some(
    (s) =>
      s.kind === "orchestrator" &&
      s.projectId === projectId &&
      s.status === "running",
  );
  return busy ? HOLD_MESSAGE : null;
}
