import { closeAction } from "$lib/logic/closeTerminal";
import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
import type { SessionInfo } from "$lib/types";

/** 2O's own "are you sure" dialog; one question at a time. */
class ConfirmDialogState {
  question = $state<{ message: string; action: string } | null>(null);
  private resolve: ((ok: boolean) => void) | null = null;

  ask(message: string, action: string): Promise<boolean> {
    this.answer(false);
    this.question = { message, action };
    return new Promise((resolve) => (this.resolve = resolve));
  }

  answer(ok: boolean) {
    this.question = null;
    this.resolve?.(ok);
    this.resolve = null;
  }
}

export const confirmDialog = new ConfirmDialogState();

/** The human closes an orchestrator (X or "Close orchestrator"): asks unless it exited. */
export async function closeOrchestrator(session: SessionInfo) {
  if (closeAction(session) === "ask") {
    const ok = await confirmDialog.ask(
      `Close "${session.title}"? This ends the orchestrator's conversation in this terminal.`,
      "Close orchestrator",
    );
    if (!ok) return;
  }
  await ss.close(session.id);
}
