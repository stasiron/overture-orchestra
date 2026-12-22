import { describe, expect, it } from "vitest";
import type { GraphCommit, SummaryView } from "$lib/types";
import {
  commitKey,
  commitRequest,
  keepCommit,
  summaryAction,
  summaryLabel,
} from "./commitSummary";

const sel = { projectId: "p", repo: "sub", hash: "abc" };
const commit = (parents: string[]): GraphCommit => ({
  hash: "abc",
  short: "abc",
  parents,
  refs: [],
  remoteRefs: [],
  subject: "s",
  author: "a",
  timeMs: 0,
  kind: null,
});
const view = (state: SummaryView["state"]): SummaryView => ({
  repo: "sub",
  branch: "",
  headSha: "abc",
  state,
  text: null,
  model: null,
  error: null,
});

describe("commit summary", () => {
  it("builds the request and the cache key", () => {
    expect(commitRequest(sel)).toEqual(sel);
    expect(commitKey(sel)).toEqual({
      projectId: "p",
      repo: "sub",
      branch: "",
      headSha: "abc",
    });
  });

  it("names the button by the kind of commit", () => {
    expect(summaryLabel(commit(["a"]))).toBe("Summary");
    expect(summaryLabel(commit(["a", "b"]))).toBe("Summarize merged work");
  });

  it("offers the button only while there is no summary", () => {
    expect(summaryAction(undefined, true)).toBe("summarize");
    expect(summaryAction(view("none"), true)).toBe("summarize");
    expect(summaryAction(view("none"), false)).toBe("enable");
    for (const s of ["pending", "done", "error"] as const)
      expect(summaryAction(view(s), false)).toBe("none");
  });

  it("closes on another branch, project, repository or a vanished commit", () => {
    const now = {
      projectId: "p",
      repo: "sub",
      graph: [commit([])],
      branchSelected: false,
    };
    expect(keepCommit(sel, now)).toBe(true);
    expect(keepCommit(sel, { ...now, branchSelected: true })).toBe(false);
    expect(keepCommit(sel, { ...now, projectId: "q" })).toBe(false);
    expect(keepCommit(sel, { ...now, repo: "" })).toBe(false);
    expect(keepCommit(sel, { ...now, graph: [] })).toBe(false);
  });
});
