import { orchestratorStart } from "$lib/api/plans";
import { sessionWrite } from "$lib/api/sessions";
import { oneLine } from "$lib/logic/deploy";
import { plansStore } from "$lib/stores/plans.svelte";
import { sessionsStore } from "$lib/stores/sessions.svelte";

/** Types `text` (one line, no Enter) into the project's orchestrator, starting one when none runs.
 *  The human reads it and sends it. Throws what the backend reported. */
export async function typeToOrchestrator(projectId: string, text: string) {
  const line = oneLine(text);
  const running = sessionsStore.list.find(
    (s) =>
      s.projectId === projectId &&
      s.kind === "orchestrator" &&
      s.status !== "exited",
  );
  if (running) {
    await sessionWrite(running.id, line);
    sessionsStore.focusId = running.id;
  } else {
    const info = await orchestratorStart({
      projectId,
      prompt: null,
      cols: 120,
      rows: 30,
    });
    sessionsStore.adopt(info, line);
  }
  plansStore.view = "terminals";
}
