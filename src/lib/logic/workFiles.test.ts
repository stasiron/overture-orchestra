import { describe, expect, it } from "vitest";
import type { ChangedFile } from "$lib/types-git-work";
import * as wf from "./workFiles";

const file = (path: string, p: Partial<ChangedFile> = {}): ChangedFile => ({
  path,
  oldPath: null,
  staged: null,
  unstaged: null,
  untracked: false,
  conflicted: false,
  ...p,
});

const FILES = [
  file("both.ts", { staged: "M", unstaged: "M" }),
  file("new name.ts", { oldPath: "old.ts", staged: "R", unstaged: "M" }),
  file("dodaj ą.txt", { untracked: true }),
  file("clash.ts", { conflicted: true }),
  file("intent.ts", { unstaged: "A" }),
  file("gone.ts", { unstaged: "D" }),
];
const groups = wf.groupFiles(FILES);
const all = new Set(groups.flatMap((g) => g.entries.map((e) => e.key)));

describe("workFiles", () => {
  it("groups files and lists a half-staged one twice", () => {
    expect(groups.map((g) => [g.id, g.entries.map((e) => e.path)])).toEqual([
      ["conflict", ["clash.ts"]],
      ["staged", ["both.ts", "new name.ts"]],
      ["unstaged", ["both.ts", "new name.ts", "intent.ts", "gone.ts"]],
      ["new", ["dodaj ą.txt"]],
    ]);
    expect(wf.groupFiles([])).toEqual([]);
  });

  it("gives each button its own files, both sides of a rename", () => {
    const sel = wf.selectedFiles(groups, all);
    expect(sel.unstage).toEqual(["both.ts", "old.ts", "new name.ts"]);
    expect(sel.stage).toEqual([
      "clash.ts",
      "both.ts",
      "new name.ts",
      "intent.ts",
      "gone.ts",
      "dodaj ą.txt",
    ]);
  });

  it("never discards new, added or conflicted files", () => {
    const sel = wf.selectedFiles(groups, all);
    expect(sel.discard).toEqual(["both.ts", "new name.ts", "gone.ts"]);
    const none = wf.selectedFiles(groups, new Set(["new:dodaj ą.txt"]));
    expect(none.discard).toEqual([]);
  });

  it("forgets ticks of entries that are gone", () => {
    const kept = wf.keepSelected(
      groups,
      new Set(["unstaged:gone.ts", "unstaged:x.ts", "new:both.ts"]),
    );
    expect([...kept]).toEqual(["unstaged:gone.ts"]);
  });

  it("notices a project folder below the repository's top", () => {
    const trees = ["C:/Code/App", "C:/Code/App/.wt/one"];
    expect(wf.insideBiggerRepo(trees, "C:\\code\\app\\")).toBe(false);
    expect(wf.insideBiggerRepo(trees, "C:\\Code\\App\\.wt\\one")).toBe(false);
    expect(wf.insideBiggerRepo(trees, "C:\\Code\\App\\web")).toBe(true);
    expect(wf.insideBiggerRepo(trees, "C:\\Code\\Apple")).toBe(false);
    expect(wf.insideBiggerRepo([], "C:\\Code\\App")).toBe(false);
  });

  it("tells merge commits by their parents in the graph", () => {
    const graph = [
      { hash: "m", parents: ["a", "b"] },
      { hash: "a", parents: ["z"] },
    ];
    expect(wf.isMergeCommit(graph, "m")).toBe(true);
    expect(wf.isMergeCommit(graph, "a")).toBe(false);
    expect(wf.isMergeCommit(graph, "old")).toBe(false);
  });

  it("calls a commit done only when HEAD moved to that message", () => {
    const before = { branch: "a", head: "1", subject: "old" };
    const done = (p: Partial<wf.HeadMark>) =>
      wf.commitDone(before, { ...before, ...p }, " fix: it's done\nwhy");
    expect(done({})).toBe(false);
    expect(done({ head: "2", subject: "fix: it's done" })).toBe(true);
    expect(done({ head: "2", subject: "AB-1 fix: it's done" })).toBe(true);
    expect(done({ head: "2", subject: "someone else's" })).toBe(false);
    expect(done({ head: "2", subject: null })).toBe(true);
    expect(done({ head: null })).toBe(false);
    expect(done({ branch: "b", head: "2", subject: "fix: it's done" })).toBe(
      false,
    );
  });
});
