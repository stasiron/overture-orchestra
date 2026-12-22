import { describe, expect, it } from "vitest";
import {
  applyAnswer,
  pendingAnswer,
  pruneTerminalAnswers,
  removeAnswer,
} from "./localAnswers";

const done = {
  id: "terminal:a",
  state: "done" as const,
  text: "ok",
  model: "m",
  error: null,
};

describe("local answers", () => {
  const waiting = { "terminal:a": pendingAnswer("terminal:a") };

  it("takes an answer only for a waiting id, with its time", () => {
    expect(applyAnswer(waiting, done, 5)["terminal:a"]).toEqual({
      ...done,
      at: 5,
    });
    expect(applyAnswer(removeAnswer(waiting, "terminal:a"), done, 5)).toEqual(
      {},
    );
  });

  it("drops closed terminals and keeps the rest", () => {
    const all = {
      ...waiting,
      "terminal:b": pendingAnswer("terminal:b"),
      chat1: pendingAnswer("chat1"),
    };
    expect(Object.keys(pruneTerminalAnswers(all, ["b"]))).toEqual([
      "terminal:b",
      "chat1",
    ]);
    expect(pruneTerminalAnswers(waiting, ["a"])).toBe(waiting);
  });
});
