import type { SessionInfo } from "$lib/types";

/** What a click on a terminal's X does: close at once, turn into "Stop?" first,
 *  or ask in a dialog (an orchestrator is a long planning conversation). */
export function closeAction(
  s: Pick<SessionInfo, "kind" | "status">,
  armed = false,
): "close" | "arm" | "ask" {
  if (s.status === "exited") return "close";
  if (s.kind === "orchestrator") return "ask";
  return s.status === "running" && !armed ? "arm" : "close";
}
