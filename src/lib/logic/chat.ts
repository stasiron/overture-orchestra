import { isMerge } from "./commitSummary";
import type { Answers } from "$lib/logic/localAnswers";
import type {
  ChatMessage,
  ChatRequest,
  ChatTopic,
  GraphCommit,
} from "$lib/types";

export const MAX_QUESTION = 1500;

/** What a chat is about; a different `key` means a new conversation. */
export interface Subject {
  key: string;
  label: string;
  /** "" = the project folder, else the submodule path. */
  repo: string;
  topic: ChatTopic;
}

/** One question; its answer is kept under `id` with the other local answers. */
export interface Turn {
  id: string;
  question: string;
}

export interface Conversation extends Subject {
  turns: Turn[];
  draft: string;
}

export const projectSubject = (repo: string): Subject => ({
  key: "project",
  label: "Project",
  repo,
  topic: { kind: "project" },
});

export const commitSubject = (c: GraphCommit, repo: string): Subject => ({
  key: `commit:${repo}:${c.hash}`,
  label: `${isMerge(c) ? "Merge" : "Commit"} ${c.short}`,
  repo,
  topic: { kind: "commit", hash: c.hash },
});

export const terminalSubject = (
  sessionId: string,
  title: string,
  text: string,
): Subject => ({
  key: `terminal:${sessionId}`,
  label: `Terminal: ${title}`,
  repo: "",
  topic: { kind: "terminal", title, text },
});

/** The same topic keeps the conversation (with the newest material), another one starts over. */
export const openWith = (
  current: Conversation | undefined,
  subject: Subject,
): Conversation =>
  current?.key === subject.key
    ? { ...current, ...subject }
    : { ...subject, turns: [], draft: "" };

/** Why the question cannot be sent; "" when it is only empty, null when it can. */
export function questionError(question: string): string | null {
  const text = question.trim();
  if (!text) return "";
  // Counted as Rust counts it: by characters, not UTF-16 units.
  return [...text].length > MAX_QUESTION
    ? `The question is too long (at most ${MAX_QUESTION} characters)`
    : null;
}

export const isWaiting = (turns: Turn[], answers: Answers) =>
  answers[turns.at(-1)?.id ?? ""]?.state === "pending";

/** The answered questions with their answers; a failed one is left out. */
function history(turns: Turn[], answers: Answers): ChatMessage[] {
  return turns.flatMap((t): ChatMessage[] => {
    const answer = answers[t.id];
    if (answer?.state !== "done") return [];
    return [
      { role: "user", text: t.question },
      { role: "bot", text: answer.text ?? "" },
    ];
  });
}

export const chatRequest = (
  c: Conversation,
  projectId: string,
  id: string,
  question: string,
  answers: Answers,
): ChatRequest => ({
  id,
  projectId,
  repo: c.repo,
  topic: c.topic,
  messages: [
    ...history(c.turns, answers),
    { role: "user", text: question.trim() },
  ],
});

/** A project without AI shows nothing of it while the local model is off. */
export const canAsk = (enabled: boolean, hideAi: boolean) => enabled || !hideAi;

export const EXAMPLES: Record<ChatTopic["kind"], string[]> = {
  project: [
    "What changed recently?",
    "Which plan steps are left?",
    "Which branches are not merged yet?",
  ],
  commit: ["What does this change?", "Which files changed?"],
  terminal: ["What was done here?", "Is it waiting for me?"],
};
