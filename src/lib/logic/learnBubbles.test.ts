import { describe, expect, it } from "vitest";
import type { Concept } from "$lib/types-learning";
import {
  addBubble,
  afterKnown,
  inView,
  standBy,
  visitOrder,
  withoutStale,
} from "./learnBubbles";
import type { Bubble } from "./learnEngine";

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
  it("keeps one ordinary, which gives way only at its own anchor", () => {
    expect(ids(add(bubble("a"), bubble("b")))).toBe("a");
    expect(ids(add(bubble("a"), bubble("c", { anchor: "a" })))).toBe("c");
    const read = bubble("a", { open: true });
    expect(ids(add(read, bubble("c", { anchor: "a" })))).toBe("a");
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

  it("pushes out the ordinary one, then the oldest warning", () => {
    const warn = { important: true };
    const three = ["a", "b", "c"].map((id) => bubble(id, warn));
    const full = add(...three, bubble("d"));
    expect(ids(add(...full, bubble("e", warn)))).toBe("abce");
    const four = [...three, bubble("d", warn)];
    expect(ids(add(...four, bubble("e")))).toBe("abcd");
    expect(ids(add(...four, bubble("e", warn)))).toBe("bcde");
  });

  it("visits important ones first, then from the newest", () => {
    const list = [
      bubble("a", { important: true }),
      bubble("b"),
      bubble("c", { important: true }),
      bubble("d"),
    ];
    expect(ids(visitOrder(list))).toBe("cadb");
  });

  it("stands by one matter until it is gone or a new warning comes", () => {
    const stood = (list: Bubble[], before?: string) =>
      standBy(visitOrder(list), before)?.id;
    const one = bubble("1");
    const warn = bubble("2", { important: true });
    expect(stood([one])).toBe("1");
    expect(stood([one, bubble("3")], "1")).toBe("1");
    expect(stood([one, warn], "1")).toBe("2");
    // An older warning does not pull him away, nor anything while he is read.
    expect(stood([warn, bubble("4", { important: true })], "4")).toBe("4");
    expect(stood([warn, bubble("3", { important: true })], "3")).toBe("3");
    expect(stood([{ ...one, open: true }, warn], "1")).toBe("1");
    expect(stood([one], "2")).toBe("1");
  });

  it("drops what was about the view the human left, not unread warnings", () => {
    const list = [
      bubble("a", { anchor: "tab.git" }),
      bubble("b", { anchor: "session.s" }),
      bubble("c", { anchor: null, event: "screen.now" }),
      bubble("d", { anchor: "tab.git", important: true }),
      bubble("e", { anchor: "session.s", important: true, open: true }),
    ];
    const see = (name: string, projectId: string | null = "p") =>
      ids(inView(list, { name, projectId }));
    expect(see("tab.git")).toBe("ad");
    expect(see("tab.git", "q")).toBe("d");
    expect(see("tab.terminals")).toBe("bde");
    expect(see("screen.now", null)).toBe("cd");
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
