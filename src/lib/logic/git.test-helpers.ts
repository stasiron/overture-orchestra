import type { BranchInfo } from "$lib/types";

export const branch = (
  name: string,
  p: Partial<BranchInfo> = {},
): BranchInfo => ({
  name,
  head: "abc",
  isCurrent: false,
  upstream: null,
  aheadUpstream: 0,
  behindUpstream: 0,
  upstreamGone: false,
  base: null,
  baseSource: "none",
  aheadBase: 0,
  behindBase: 0,
  mergedIntoBase: false,
  worktreePath: null,
  lastCommit: {
    hash: "abc",
    short: "abc",
    subject: "feat: x",
    author: "A",
    timeMs: 0,
    kind: "feat",
    scope: null,
    breaking: false,
  },
  task: null,
  conflict: { state: "clean" },
  conflictsWith: [],
  ...p,
});
