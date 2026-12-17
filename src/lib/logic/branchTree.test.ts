import { describe, expect, it } from "vitest";
import { buildTree } from "./branchTree";
import { branch } from "./git.test-helpers";

describe("buildTree", () => {
  it("nests branches under their bases, unknown bases last", () => {
    const rows = buildTree(
      [
        branch("feat/b", { base: "main" }),
        branch("2o/a/step-1", { base: "feat/a" }),
        branch("main"),
        branch("feat/a", { base: "main" }),
        branch("wip", { base: "deleted" }),
        branch("loose"),
      ],
      "main",
    );
    expect(rows.map((r) => [r.branch.name, r.depth, r.orphan])).toEqual([
      ["main", 0, false],
      ["feat/a", 1, false],
      ["2o/a/step-1", 2, false],
      ["feat/b", 1, false],
      ["loose", 0, true],
      ["wip", 0, true],
    ]);
  });
  it("survives bases that form a loop", () => {
    const rows = buildTree(
      [branch("x", { base: "y" }), branch("y", { base: "x" }), branch("main")],
      "main",
    );
    expect(rows.map((r) => r.branch.name)).toEqual(["main", "x", "y"]);
  });
});
