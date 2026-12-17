import { describe, expect, it } from "vitest";
import type { RepoSnapshot } from "$lib/types";
import { branch } from "./git.test-helpers";
import { miniBranches, miniState } from "./gitMini";

describe("mini git", () => {
  it("names each branch state", () => {
    expect(miniState(branch("b", { uncommitted: 6 }))?.label).toBe("6 files");
    expect(miniState(branch("b", { aheadBase: 1 }))?.label).toBe("1 commit");
    expect(miniState(branch("b", { mergedIntoBase: true }))?.state).toBe(
      "merged",
    );
    expect(miniState(branch("b", { worktreePath: "C:/wt" }))?.label).toBe(
      "starting",
    );
    const clash = branch("b", {
      conflictsWith: [{ branch: "x", files: ["a"] }],
    });
    expect(miniState(clash)?.state).toBe("conflict");
    expect(miniState(branch("b"))).toBeNull();
  });

  it("lists the urgent branches first and skips the default one", () => {
    const snap = {
      repo: "party-games",
      defaultBranch: "main",
      branches: [
        branch("main", { aheadBase: 3 }),
        branch("2o/a/step-2", { aheadBase: 1 }),
        branch("2o/a/step-4", { uncommitted: 1 }),
        branch("feat/x", { conflict: { state: "conflicts", files: [] } }),
        branch("old"),
      ],
    } as unknown as RepoSnapshot;
    expect(miniBranches([snap]).map((b) => b.name)).toEqual([
      "feat/x",
      "2o/a/step-4",
      "2o/a/step-2",
    ]);
    expect(miniBranches([snap], 1)).toHaveLength(1);
  });
});
