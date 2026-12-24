import { describe, expect, it } from "vitest";
import type { Concept, Reaction } from "$lib/types-learning";
import {
  addBubble,
  afterKnown,
  decide,
  isPresent,
  levelOf,
  visitOrder,
  withoutStale,
  type Bubble,
  type EngineState,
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
const reaction = (event: string, p: Partial<Reaction> = {}): Reaction => ({
  event,
  concept: "commit",
  text: "done",
  ...p,
});
const state = (p: Partial<EngineState> = {}): EngineState => ({
  pack: {
    concepts: [concept("commit")],
    reactions: [
      reaction("git.commit"),
      reaction("git.conflict", { important: true }),
    ],
  },
  config: { frequency: "often", mutedTopics: [] },
  progress: {},
  present: true,
  nowMs: 1_000_000,
  lastOrdinaryMs: 0,
  quietUntilMs: 0,
  ...p,
});
const event = (name: string) => ({ name, projectId: "p", anchor: "tab.git" });
const said = (name: string, p: Partial<EngineState> = {}) =>
  decide(event(name), state(p));
const seen = (n: number, known = false) => ({
  commit: { seen: n, lastSeenMs: 0, known },
});

describe("decide", () => {
  it("knocks with the concept and the reaction text", () => {
    expect(said("git.commit")).toMatchObject({
      text: "done",
      level: "full",
      open: false,
      important: false,
      anchor: "tab.git",
      concept: { id: "commit" },
    });
  });

  it("says nothing when inactive, muted or without a reaction", () => {
    expect(said("git.commit", { pack: null })).toBeNull();
    const muted = { frequency: "often", mutedTopics: ["git"] } as const;
    const config = { ...muted, mutedTopics: [...muted.mutedTopics] };
    expect(said("git.conflict", { config })).toBeNull();
    expect(said("git.push")).toBeNull();
  });

  it("drops ordinary reactions of an absent or quiet human", () => {
    for (const p of [{ present: false }, { quietUntilMs: 1_000_001 }]) {
      expect(said("git.commit", p)).toBeNull();
      expect(said("git.conflict", p)).not.toBeNull();
    }
  });

  it("keeps the gap of each frequency, except for important ones", () => {
    const gaps = { often: 20_000, normal: 60_000, rare: 300_000 } as const;
    for (const [frequency, gap] of Object.entries(gaps)) {
      const p = {
        config: { frequency: frequency as "often", mutedTopics: [] },
      };
      const early = { ...p, lastOrdinaryMs: 1_000_000 - gap + 1 };
      expect(said("git.commit", early)).toBeNull();
      expect(said("git.conflict", early)).not.toBeNull();
      const due = { ...p, lastOrdinaryMs: 1_000_000 - gap };
      expect(said("git.commit", due)).not.toBeNull();
    }
  });

  it("explains fully once, shortly twice, then only warns", () => {
    const levels = (important: boolean) =>
      [0, 1, 2, 3].map((n) => levelOf(seen(n).commit, important));
    expect(levels(false)).toEqual(["full", "short", "short", null]);
    expect(levels(true)).toEqual(["full", "short", "short", "text"]);
    expect(said("git.commit", { progress: seen(3) })).toBeNull();
  });

  it("goes quiet after 'I know this'", () => {
    const progress = seen(0, true);
    expect(said("git.commit", { progress })).toBeNull();
    expect(said("git.conflict", { progress })?.level).toBe("text");
  });
});

describe("presence", () => {
  const human = { visible: true, focused: true, lastActiveMs: 0 };
  it("needs a visible, focused window and input within 60 s", () => {
    expect(isPresent(human, 60_000)).toBe(true);
    expect(isPresent(human, 60_001)).toBe(false);
    expect(isPresent({ ...human, visible: false }, 0)).toBe(false);
    expect(isPresent({ ...human, focused: false }, 0)).toBe(false);
  });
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
