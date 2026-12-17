import { describe, expect, it } from "vitest";
import type { RepoSnapshot } from "$lib/types";
import { branch } from "./git.test-helpers";
import { pickRepo, repoLabel } from "./repos";

const snap = (repo: string, names: string[]): RepoSnapshot => ({
  repo,
  defaultBranch: "main",
  branches: names.map((n) => branch(n)),
  worktrees: [],
  dirty: false,
  warnings: [],
  takenAtMs: 0,
});

describe("pickRepo", () => {
  it("prefers the repository with step branches", () => {
    expect(
      pickRepo([snap("", ["main"]), snap("game", ["main", "2o/a/step-1"])]),
    ).toBe("game");
    expect(pickRepo([snap("", ["main"]), snap("game", ["main"])])).toBe("");
    expect(pickRepo([])).toBe("");
    expect(repoLabel("")).toBe("project");
  });
});
