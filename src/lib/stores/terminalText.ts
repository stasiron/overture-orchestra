import { terminalSummary } from "$lib/api/local";
import { terminalAnswerId } from "$lib/logic/localAnswers";
import { localAnswersStore } from "$lib/stores/localAnswers.svelte";
import { summariesStore } from "$lib/stores/summaries.svelte";
import type { SessionInfo } from "$lib/types";

const readers = new Map<string, () => string>();

/** A terminal registers how to read its text; returns the unregister function. */
export function registerTerminalText(id: string, read: () => string) {
  readers.set(id, read);
  return () => {
    if (readers.get(id) === read) readers.delete(id);
  };
}

/** Plain text of an open terminal, "" when there is none. */
export const terminalText = (id: string): string => readers.get(id)?.() ?? "";

/** The click on "Summary" or "Summarize again". */
export function summarizeTerminal(session: SessionInfo) {
  const id = terminalAnswerId(session.id);
  if (!summariesStore.enabled)
    return localAnswersStore.fail(id, "Local summaries are off");
  const text = terminalText(session.id);
  if (!text.trim())
    return localAnswersStore.fail(id, "Nothing to summarize yet");
  void localAnswersStore.ask(id, () =>
    terminalSummary(session.projectId, session.id, session.title, text),
  );
}
