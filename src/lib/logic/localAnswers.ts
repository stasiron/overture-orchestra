import type { LocalAnswer } from "$lib/types";

/** An answer and when its text (or error) arrived; `at` is null while pending. */
export type TimedAnswer = LocalAnswer & { at: number | null };

export type Answers = Record<string, TimedAnswer>;

export const terminalAnswerId = (sessionId: string) => `terminal:${sessionId}`;

export const pendingAnswer = (id: string): TimedAnswer => ({
  id,
  state: "pending",
  text: null,
  model: null,
  error: null,
  at: null,
});

/** Takes an answer only when something waits for that id: a removed one does not come back. */
export function applyAnswer(
  answers: Answers,
  answer: LocalAnswer,
  now: number,
): Answers {
  if (!(answer.id in answers)) return answers;
  const at = answer.state === "pending" ? null : now;
  return { ...answers, [answer.id]: { ...answer, at } };
}

export function removeAnswer(answers: Answers, id: string): Answers {
  const { [id]: _, ...rest } = answers;
  return rest;
}

/** Drops the summaries of terminals that are not open any more; other answers stay. */
export function pruneTerminalAnswers(
  answers: Answers,
  sessionIds: string[],
): Answers {
  const open = new Set(sessionIds.map(terminalAnswerId));
  const gone = Object.keys(answers).filter(
    (id) => id.startsWith("terminal:") && !open.has(id),
  );
  return gone.length ? gone.reduce(removeAnswer, answers) : answers;
}
