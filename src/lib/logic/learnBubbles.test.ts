import { describe, expect, it } from "vitest";
import type { Concept } from "$lib/types-learning";
import {
  addBubble,
  afterKnown,
  visitOrder,
  withoutStale,
  type Bubble,
} from "./learnEngine";

const concept = (id: string): Concept => ({
  id,
  topic: "git",
  title: id,
  short: "s",
  full: "f",
  why: "w",
  example: "",
});

const bubble = (id: string, p: Partial<Bubble> = {}): Bubble => ({
  id,
  event: "x",
  projectId: "p",
  anchor: id,
  concept: concept("commit"),
  text: "t",
  important: false,
  level: "full",
  open: false,
  ...p,
});
const ids = (list: Bubble[]) => list.map((b) => b.id).join("");
const add = (...list: Bubble[]) => list.reduce(addBubble, [] as Bubble[]);

describe("bubbles", () => {
  it("keeps one per anchor, the newer one", () => {
    const list = add(bubble("a"), bubble("b"), bubble("c", { anchor: "a" }));
    expect(ids(list)).toBe("bc");
  });

  it("keeps an unread warning when something else happens at its anchor", () => {
    const warn = { anchor: "a", important: true };
    const secret = bubble("a", { ...warn, event: "git.secret-file" });
    const conflict = bubble("b", { ...warn, event: "git.conflict" });
    const stage = bubble("c", { anchor: "a", event: "git.stageAll" });
    expect(ids(add(secret, conflict, stage))).toBe("abc");
    expect(ids(add({ ...secret, open: true }, stage))).toBe("c");
    expect(ids(add(secret, { ...secret, id: "d" }))).toBe("d");
  });

  it("pushes out the oldest ordinary one with the fifth", () => {
    const warn = { important: true };
    const four = [bubble("a", warn), bubble("b"), bubble("c"), bubble("d")];
    expect(ids(add(...four, bubble("e")))).toBe("acde");
    const full = ["a", "b", "c", "d"].map((id) => bubble(id, warn));
    expect(ids(add(...full, bubble("e")))).toBe("abcd");
    expect(ids(add(...full, bubble("e", warn)))).toBe("bcde");
  });

  it("visits important ones first, then from the newest", () => {
    const list = add(
      bubble("a", { important: true }),
      bubble("b"),
      bubble("c", { important: true }),
      bubble("d"),
    );
    expect(ids(visitOrder(list))).toBe("cadb");
  });

  it("silences the known concept, but keeps its warnings", () => {
    const other = { concept: concept("push") };
    const list = [
      bubble("a"),
      bubble("b"),
      bubble("c", { important: true }),
      bubble("d", other),
    ];
    const left = afterKnown(list, "a");
    expect(ids(left)).toBe("cd");
    expect(left.map((b) => b.level)).toEqual(["text", "full"]);
  });

  it("drops bubbles of closed sessions and of waiting that ended", () => {
    const at = (id: string, p: Partial<Bubble> = {}) =>
      bubble(id, { anchor: `session.${id}`, event: "agent.waiting", ...p });
    const list = [at("a"), at("b"), at("c", { open: true }), at("d")];
    const left = withoutStale(
      [...list, bubble("e")],
      [
        { id: "a", status: "waiting" },
        { id: "b", status: "running" },
        { id: "c", status: "running" },
      ],
    );
    expect(ids(left)).toBe("ace");
  });
});
