import { describe, expect, it } from "vitest";
import {
  applyAnswer,
  pendingAnswer,
  removeAnswer,
  type Answers,
} from "./localAnswers";
import type { GraphCommit, LocalAnswer } from "$lib/types";
import {
  canAsk,
  chatRequest,
  commitSubject,
  isWaiting,
  MAX_QUESTION,
  openWith,
  projectSubject,
  questionError,
  terminalSubject,
} from "./chat";

const commit = (parents: string[]): GraphCommit => ({
  hash: "abc1234def",
  short: "abc1234",
  parents,
  refs: [],
  remoteRefs: [],
  subject: "s",
  author: "a",
  timeMs: 0,
  kind: null,
});

const done = (id: string, text: string): LocalAnswer => ({
  id,
  state: "done",
  text,
  model: "m",
  error: null,
});

describe("topics", () => {
  it("labels project, commit, merge and terminal", () => {
    expect(projectSubject("").label).toBe("Project");
    expect(commitSubject(commit(["a"]), "").label).toBe("Commit abc1234");
    expect(commitSubject(commit(["a", "b"]), "").label).toBe("Merge abc1234");
    expect(terminalSubject("s1", "PowerShell", "x").label).toBe(
      "Terminal: PowerShell",
    );
  });

  it("keeps the conversation of the same topic with the newest material", () => {
    const first = openWith(undefined, terminalSubject("s1", "T", "old"));
    first.turns.push({ id: "q1", question: "?" });
    const same = openWith(first, terminalSubject("s1", "T", "new"));
    expect(same.turns).toHaveLength(1);
    expect(same.topic).toMatchObject({ text: "new" });
  });

  it("starts over for another topic", () => {
    const first = openWith(undefined, projectSubject(""));
    first.turns.push({ id: "q1", question: "?" });
    const next = openWith(first, commitSubject(commit(["a"]), "sub"));
    expect(next).toMatchObject({ turns: [], draft: "", repo: "sub" });
  });
});

describe("questions", () => {
  it("refuses an empty or a too long one, counting characters", () => {
    expect(questionError("  \n")).toBe("");
    expect(questionError("😀".repeat(MAX_QUESTION))).toBeNull();
    expect(questionError("a".repeat(MAX_QUESTION + 1))).toContain("too long");
  });

  it("builds a request from the answered turns and the new question", () => {
    const c = openWith(undefined, projectSubject("sub"));
    c.turns.push({ id: "q1", question: "one" }, { id: "q2", question: "bad" });
    const answers: Answers = {
      q1: { ...done("q1", "first"), at: 1 },
      q2: { ...pendingAnswer("q2"), state: "error" },
    };
    expect(chatRequest(c, "p", "q3", " two ", answers)).toEqual({
      id: "q3",
      projectId: "p",
      repo: "sub",
      topic: { kind: "project" },
      messages: [
        { role: "user", text: "one" },
        { role: "bot", text: "first" },
        { role: "user", text: "two" },
      ],
    });
  });
});

describe("answers", () => {
  it("waits only for the last question", () => {
    const turns = [{ id: "q1", question: "one" }];
    let answers: Answers = { q1: pendingAnswer("q1") };
    expect(isWaiting(turns, answers)).toBe(true);
    answers = applyAnswer(answers, done("q1", "ok"), 1);
    expect(isWaiting(turns, answers)).toBe(false);
    expect(isWaiting([], answers)).toBe(false);
  });

  it("drops an answer that comes after New chat", () => {
    const answers = removeAnswer({ q1: pendingAnswer("q1") }, "q1");
    expect(applyAnswer(answers, done("q1", "late"), 1)).toEqual({});
  });

  it("hides Ask only without AI and with the model off", () => {
    expect(canAsk(false, true)).toBe(false);
    expect(canAsk(true, true)).toBe(true);
    expect(canAsk(false, false)).toBe(true);
  });
});
