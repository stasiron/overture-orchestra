import { describe, expect, it } from "vitest";
import type { RepoSnapshot } from "$lib/types";
import { branch } from "./git.test-helpers";
import {
  miniTree,
  shortName,
  treePrefixes,
  MAX_TREE_ROWS,
} from "./gitMiniTree";

const snap = (bs: ReturnType<typeof branch>[], repo = ""): RepoSnapshot =>
  ({ repo, defaultBranch: "main", branches: bs }) as unknown as RepoSnapshot;

describe("shortName", () => {
  it("shortens step branches only", () => {
    expect(shortName("2o/polish/step-4")).toBe("polish/step-4");
    expect(shortName("feat/x")).toBe("feat/x");
  });
});

describe("miniTree", () => {
  it("is empty when no branch has a state", () => {
    expect(miniTree([snap([branch("a")])])).toEqual({ rows: [], more: 0 });
  });

  it("puts the default branch at the root", () => {
    const t = miniTree([snap([branch("main"), branch("a", { aheadBase: 1 })])]);
    expect(t.rows.map((r) => [r.name, r.depth, r.state])).toEqual([
      ["main", 0, null],
      ["a", 1, "commits"],
    ]);
  });

  it("nests children under their base and marks last", () => {
    const t = miniTree([
      snap([
        branch("a", { base: "main", aheadBase: 1 }),
        branch("b", { base: "a", aheadBase: 2 }),
        branch("c", { base: "main", aheadBase: 1 }),
      ]),
    ]);
    expect(t.rows.map((r) => [r.name, r.depth, r.last])).toEqual([
      ["main", 0, true],
      ["a", 1, false],
      ["b", 2, true],
      ["c", 1, true],
    ]);
  });

  it("puts branches without a base under the root", () => {
    const t = miniTree([snap([branch("a", { uncommitted: 2 })])]);
    expect(t.rows[1]).toMatchObject({ depth: 1, state: "work" });
  });

  it("keeps a stateless branch when it has visible children", () => {
    const t = miniTree([
      snap([
        branch("p", { base: "main" }),
        branch("k", { base: "p", aheadBase: 1 }),
      ]),
    ]);
    expect(t.rows.map((r) => [r.name, r.state])).toEqual([
      ["main", null],
      ["p", null],
      ["k", "commits"],
    ]);
  });

  it("skips stateless leaves", () => {
    const t = miniTree([snap([branch("a", { aheadBase: 1 }), branch("idle")])]);
    expect(t.rows.map((r) => r.name)).toEqual(["main", "a"]);
  });

  it("uses short names and states from miniState", () => {
    const t = miniTree([
      snap([
        branch("2o/polish/step-4", {
          conflictsWith: [{ branch: "x", files: [] }],
        }),
      ]),
    ]);
    expect(t.rows[1]).toMatchObject({
      name: "polish/step-4",
      state: "conflict",
    });
    expect(t.rows[1].title).toContain("2o/polish/step-4");
  });

  it("survives a base loop", () => {
    const t = miniTree([
      snap([
        branch("a", { base: "b", aheadBase: 1 }),
        branch("b", { base: "a", aheadBase: 1 }),
      ]),
    ]);
    expect(t.rows.map((r) => r.name).sort()).toEqual(["a", "b", "main"]);
  });

  it("prefixes submodule roots and keeps keys unique", () => {
    const t = miniTree([
      snap([branch("a", { aheadBase: 1 })]),
      snap([branch("a", { aheadBase: 1 })], "sub"),
    ]);
    expect(t.rows[2].name).toBe("sub: main");
    expect(new Set(t.rows.map((r) => r.key)).size).toBe(4);
  });

  it("limits rows and counts the rest", () => {
    const bs = Array.from({ length: 20 }, (_, i) =>
      branch(`b${i}`, { aheadBase: 1 }),
    );
    const t = miniTree([snap(bs)]);
    expect(t.rows).toHaveLength(MAX_TREE_ROWS);
    expect(t.more).toBe(21 - MAX_TREE_ROWS);
  });
});

describe("treePrefixes", () => {
  it("draws vertical bars only for open ancestors", () => {
    const t = miniTree([
      snap([
        branch("a", { base: "main", aheadBase: 1 }),
        branch("a1", { base: "a", aheadBase: 1 }),
        branch("a2", { base: "a", aheadBase: 1 }),
        branch("b", { base: "main", aheadBase: 1 }),
        branch("b1", { base: "b", aheadBase: 1 }),
      ]),
    ]);
    expect(treePrefixes(t.rows)).toEqual([
      "",
      "├─",
      "│ ├─",
      "│ └─",
      "└─",
      "  └─",
    ]);
  });
});
