import { describe, expect, it } from "vitest";
import type { Concept, Progress } from "$lib/types-learning";
import {
  conceptState,
  conceptTitleMap,
  countConcepts,
  formatLogTime,
  groupConcepts,
  sortLog,
  toggleMutedTopic,
} from "./learnView";

const concepts: Concept[] = [
  {
    id: "commit",
    topic: "git",
    title: "Commit",
    short: "A snapshot of changes.",
    full: "Saves staged files into history.",
    why: "Lets you go back later.",
    example: "Save after adding login.",
  },
  {
    id: "branch",
    topic: "git",
    title: "Branch",
    short: "A parallel line of work.",
    full: "Work safely away from main.",
    why: "Keeps main working.",
    example: "",
  },
  {
    id: "prompt",
    topic: "prompts",
    title: "Prompt",
    short: "Your task for the agent.",
    full: "Clear details lead to better results.",
    why: "Agents cannot read your mind.",
    example: "Ask for tests too.",
  },
];

const progress: Progress = {
  version: 1,
  concepts: {
    commit: { seen: 2, lastSeenMs: 200, known: false },
    branch: { seen: 1, lastSeenMs: 300, known: true },
  },
  log: [
    {
      atMs: 1000,
      conceptId: "commit",
      event: "git.commit",
      projectId: null,
      text: "First",
    },
    {
      atMs: 3000,
      conceptId: "branch",
      event: "git.branch",
      projectId: "p1",
      text: "Latest",
    },
    {
      atMs: 2000,
      conceptId: "commit",
      event: "git.commit",
      projectId: null,
      text: "Middle",
    },
  ],
};

describe("conceptState and countConcepts", () => {
  it("classifies concepts as new, seen, or known", () => {
    expect(conceptState(progress, "commit")).toBe("seen");
    expect(conceptState(progress, "branch")).toBe("known");
    expect(conceptState(progress, "prompt")).toBe("new");
    expect(conceptState(null, "commit")).toBe("new");
  });

  it("counts each state accurately", () => {
    expect(countConcepts(concepts, progress)).toEqual({
      total: 3,
      new: 1,
      seen: 1,
      known: 1,
    });
  });
});

describe("groupConcepts", () => {
  it("groups by topic order and omits empty groups", () => {
    const groups = groupConcepts(concepts, progress, "");
    expect(groups.map((g) => g.topic)).toEqual(["git", "prompts"]);
    expect(groups[0].counts).toEqual({ total: 2, new: 0, seen: 1, known: 1 });
    expect(groups[0].items.map((i) => i.concept.id)).toEqual([
      "commit",
      "branch",
    ]);
  });

  it("filters case-insensitively across title, content, and topic", () => {
    expect(groupConcepts(concepts, progress, "SNAPSHOT").length).toBe(1);
    expect(groupConcepts(concepts, progress, "mind")[0].topic).toBe("prompts");
    expect(groupConcepts(concepts, progress, "git")[0].items.length).toBe(2);
    expect(groupConcepts(concepts, progress, "nonexistent")).toEqual([]);
  });
});

describe("log helpers", () => {
  it("sorts newest first without mutating input", () => {
    const sorted = sortLog(progress.log);
    expect(sorted.map((e) => e.text)).toEqual(["Latest", "Middle", "First"]);
    expect(progress.log[0].text).toBe("First");
  });

  it("builds a title lookup map", () => {
    expect(conceptTitleMap(concepts)).toEqual({
      commit: "Commit",
      branch: "Branch",
      prompt: "Prompt",
    });
  });

  it("formats valid timestamps and hides invalid ones", () => {
    expect(formatLogTime(0)).toBe("");
    expect(formatLogTime(-1)).toBe("");
    expect(formatLogTime(1_700_000_000_000).length).toBeGreaterThan(0);
  });
});

describe("toggleMutedTopic", () => {
  it("adds and removes topics without mutating input", () => {
    const initial: ("git" | "agents")[] = ["git"];
    expect(toggleMutedTopic(initial, "agents")).toEqual(["git", "agents"]);
    expect(toggleMutedTopic(initial, "git")).toEqual([]);
    expect(initial).toEqual(["git"]);
  });
});
