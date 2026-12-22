import { describe, expect, it } from "vitest";
import { GIT_ACTIONS } from "./gitCommands";
import { gitLesson } from "./gitLessons";

const withRisk = (risk: string) =>
  GIT_ACTIONS.filter((action) => gitLesson(action).risk === risk);

describe("gitLesson", () => {
  it.each(GIT_ACTIONS)("explains %s in full sentences", (action) => {
    const { title, what, changes, undo } = gitLesson(action);
    expect(title).not.toBe("");
    for (const text of [what, changes, undo]) {
      expect(text).toMatch(/^[A-Z].*\.$/);
    }
  });

  it("rates the risk as in the plan", () => {
    expect(withRisk("safe")).toEqual(["fetch", "stage", "stageAll", "unstage"]);
    expect(withRisk("danger")).toEqual(["abortMerge", "undoCommit", "discard"]);
  });

  it("says that discarded changes are gone", () => {
    expect(gitLesson("discard").undo).toContain("cannot be recovered");
  });

  it("never teaches a command 2O refuses to run", () => {
    for (const action of GIT_ACTIONS) {
      expect(Object.values(gitLesson(action)).join(" ")).not.toMatch(
        /--force|--hard|git clean|git rebase|branch -D/,
      );
    }
  });
});
