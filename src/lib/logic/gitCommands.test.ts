import { describe, expect, it } from "vitest";
import {
  GIT_ACTIONS,
  TOO_LONG,
  gitCommand,
  type GitAction,
  type GitInput,
} from "./gitCommands";
import {
  BAD_BRANCH,
  BAD_HASH,
  BAD_REMOTE,
  BAD_REPO,
  BAD_URL,
  NO_FILES,
  NO_MESSAGE,
  TOO_MANY,
} from "./gitQuote";

const text = (action: GitAction, input: GitInput = {}, repo = "") => {
  const result = gitCommand(action, input, repo);
  return result.ok ? result.command : result.error;
};

/** Every action with valid input and the exact command from the plan. */
const TABLE: Record<GitAction, [GitInput, string]> = {
  fetch: [{}, "git fetch --prune"],
  pull: [{}, "git pull --ff-only"],
  pullMerge: [{}, "git pull --no-rebase --no-edit"],
  push: [{ branch: "x", upstream: null }, "git push -u 'origin' 'x'"],
  stage: [{ files: ["a b", "ż"] }, "git add -- 'a b' 'ż'"],
  stageAll: [{}, "git add -A"],
  unstage: [{ files: ["a"] }, "git restore --staged -- 'a'"],
  commit: [{ message: "it's\n\nwhy" }, "git commit -m 'it''s' -m 'why'"],
  stash: [{ message: "a \r\n\n b" }, "git stash push -u -m 'a b'"],
  stashPop: [{}, "git stash pop"],
  newBranch: [{ branch: "x" }, "git switch -c 'x'"],
  switch: [{ branch: "x" }, "git switch 'x'"],
  checkoutRemote: [{ branch: "origin/x" }, "git switch --track 'origin/x'"],
  mergeBase: [{ branch: "origin/main" }, "git merge --no-edit 'origin/main'"],
  abortMerge: [{}, "git merge --abort"],
  undoCommit: [{}, "git reset --soft HEAD~1"],
  revert: [{ hash: "abc1234" }, "git revert --no-edit abc1234"],
  discard: [{ files: ["a"] }, "git restore -- 'a'"],
  clone: [{ url: "https://h.io/o/r" }, "git clone 'https://h.io/o/r' ."],
};

describe("gitCommand", () => {
  it.each(GIT_ACTIONS)("builds %s", (action) => {
    const [input, command] = TABLE[action];
    expect(gitCommand(action, input, "")).toEqual({
      ok: true,
      action,
      command,
    });
  });

  it("never forces, cleans or deletes", () => {
    for (const action of GIT_ACTIONS) {
      for (const repo of ["", "libs/ui"]) {
        expect(text(action, TABLE[action][0], repo)).not.toMatch(
          /--force|--hard|\bclean\b|\brebase (?!-)| -[Df]\b/,
        );
      }
    }
  });

  it("runs in a submodule", () => {
    expect(text("fetch", {}, "libs/my ui")).toBe(
      "git -C 'libs/my ui' fetch --prune",
    );
    for (const repo of ["../x", "C:/x", "x';calc;'", "x$(x)", "."]) {
      expect(text("fetch", {}, repo)).toBe(BAD_REPO);
    }
  });

  it("pushes to the linked branch, or links it first", () => {
    expect(text("push", { branch: "x", upstream: "origin/x" })).toBe(
      "git push",
    );
    expect(text("push", { branch: "x", remote: "fork" })).toBe(
      "git push -u 'fork' 'x'",
    );
    expect(text("push", { branch: null })).toBe(BAD_BRANCH);
    expect(text("push", { branch: "+x" })).toBe(BAD_BRANCH);
    expect(text("push", { branch: "x", remote: "-f" })).toBe(BAD_REMOTE);
  });

  it("switches to the local copy of a server branch", () => {
    const branch = "origin/x";
    expect(text("checkoutRemote", { branch, local: "x" })).toBe(
      "git switch 'x'",
    );
    expect(text("checkoutRemote", { branch, local: "-f" })).toBe(BAD_BRANCH);
  });

  it("turns patterns off for file names with brackets", () => {
    const files = ["a.txt", "zażółć [1].txt"];
    const names = "'a.txt' 'zażółć [1].txt'";
    const git = "git --literal-pathspecs";
    expect(text("stage", { files })).toBe(`${git} add -- ${names}`);
    expect(text("unstage", { files })).toBe(
      `${git} restore --staged -- ${names}`,
    );
    expect(text("discard", { files }, "ui")).toBe(
      `git -C 'ui' --literal-pathspecs restore -- ${names}`,
    );
  });

  it("refuses bad names in every action that takes one", () => {
    for (const bad of ["x';calc;'", "$(x)", "-f", "a..b"]) {
      for (const action of [
        "push",
        "newBranch",
        "switch",
        "checkoutRemote",
        "mergeBase",
      ] as const) {
        expect(text(action, { branch: bad }), action).toBe(BAD_BRANCH);
      }
    }
    for (const bad of ["x';calc;'", "$(x)", "../x", "."]) {
      for (const action of ["stage", "unstage", "discard"] as const) {
        expect(gitCommand(action, { files: [bad] }, "").ok).toBe(false);
      }
    }
    expect(text("revert", { hash: "HEAD" })).toBe(BAD_HASH);
    expect(text("clone", { url: "https://u:p@h/r" })).toBe(BAD_URL);
  });

  it("refuses missing input", () => {
    for (const [action, error] of [
      ["switch", BAD_BRANCH],
      ["stage", NO_FILES],
      ["discard", NO_FILES],
      ["commit", NO_MESSAGE],
      ["stash", NO_MESSAGE],
      ["revert", BAD_HASH],
      ["clone", BAD_URL],
    ] as const) {
      expect(text(action), action).toBe(error);
    }
  });

  it("refuses commands over 6000 characters", () => {
    const files = Array.from({ length: 40 }, (_, i) => "d".repeat(150) + i);
    expect(text("stage", { files })).toBe(TOO_MANY);
    expect(text("commit", { message: "x".repeat(6000) })).toBe(TOO_LONG);
  });
});
