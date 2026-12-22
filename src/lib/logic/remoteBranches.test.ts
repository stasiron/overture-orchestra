import { describe, expect, it } from "vitest";
import type { RemoteBranch } from "$lib/types-git-remote";
import {
  classifyDiffLines,
  defaultGraphScope,
  findRemoteByShort,
  remoteDisplayName,
  remoteDistance,
  remoteShortRef,
  shortRefName,
  splitRemoteBranches,
} from "./remoteBranches";

const remote = (
  name: string,
  over: Partial<RemoteBranch> = {},
): RemoteBranch => ({
  refName: `refs/remotes/origin/${name}`,
  remote: "origin",
  name,
  head: "1111111",
  lastCommit: {
    hash: "1111111",
    short: "1111111",
    subject: `feat: ${name}`,
    author: "Ann",
    timeMs: 1000,
    kind: "feat",
    scope: null,
    breaking: false,
  },
  local: null,
  aheadBase: 0,
  behindBase: 0,
  merged: false,
  ...over,
});

describe("remoteBranches", () => {
  it("defaults Graph to All when AI is hidden, else Local", () => {
    expect(defaultGraphScope(true)).toBe("all");
    expect(defaultGraphScope(false)).toBe("local");
  });

  it("formats remote names and distances", () => {
    const a = remote("feat/x", { aheadBase: 2, behindBase: 1 });
    const b = remote("hotfix", { remote: "upstream" });
    expect(remoteShortRef(a)).toBe("origin/feat/x");
    expect(remoteDisplayName(a)).toBe("feat/x");
    expect(remoteDisplayName(b)).toBe("upstream/hotfix");
    expect(shortRefName("refs/remotes/origin/main")).toBe("origin/main");
    expect(shortRefName(null)).toBe("");
    expect(remoteDistance(a)).toBe("+2 −1");
    expect(remoteDistance(b)).toBe("");
  });

  it("sorts newest first and splits merged branches", () => {
    const older = remote("a", {
      lastCommit: { ...remote("a").lastCommit, timeMs: 100 },
    });
    const newer = remote("b", {
      lastCommit: { ...remote("b").lastCommit, timeMs: 300 },
    });
    const done = remote("c", {
      merged: true,
      lastCommit: { ...remote("c").lastCommit, timeMs: 500 },
    });
    const { active, merged } = splitRemoteBranches([older, done, newer]);
    expect(active.map((b) => b.name)).toEqual(["b", "a"]);
    expect(merged.map((b) => b.name)).toEqual(["c"]);
    expect(findRemoteByShort([older, newer], "origin/b")?.name).toBe("b");
    expect(findRemoteByShort([older], "origin/missing")).toBeUndefined();
  });

  it("classifies diff lines without stripping HTML-like text", () => {
    const text = [
      "diff --git a/a.ts b/a.ts",
      "--- a/a.ts",
      "+++ b/a.ts",
      "@@ -1,2 +1,2 @@",
      "-const x = '<script>';",
      "+const x = '<b>ok</b>';",
      " unchanged",
      "",
    ].join("\n");
    const lines = classifyDiffLines(text);
    expect(lines.map((l) => l.kind)).toEqual([
      "meta",
      "meta",
      "meta",
      "hunk",
      "del",
      "add",
      "ctx",
    ]);
    expect(lines[4].text).toBe("-const x = '<script>';");
    expect(classifyDiffLines("")).toEqual([]);
  });
});
