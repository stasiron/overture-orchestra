import { describe, expect, it } from "vitest";
import type { Plan, RepoSnapshot, SummaryView } from "$lib/types";
import { branch } from "./git.test-helpers";
import {
  branchesToSummarize,
  buildSummaryRequest,
  canSummarize,
  shortSummaryError,
  summaryDisplay,
  summaryId,
  summaryKeysFor,
} from "./summary";

const snap = (repo: string, ...branches: ReturnType<typeof branch>[]) =>
  ({ repo, defaultBranch: "main", branches }) as unknown as RepoSnapshot;

const plan = {
  id: "local-model",
  slug: "local-model",
  steps: [{ id: 8, title: "Show summaries", task: "Render branch summaries." }],
} as unknown as Plan;

const view = (
  branchName: string,
  headSha: string,
  state: SummaryView["state"],
  extra: Partial<SummaryView> = {},
): SummaryView => ({
  repo: "C:/repo",
  branch: branchName,
  headSha,
  state,
  text: null,
  model: null,
  error: null,
  ...extra,
});

describe("summary logic", () => {
  it("picks only unmerged branches ahead of a base with commits", () => {
    const ok = branch("feat/a", { base: "main", aheadBase: 2 });
    const merged = branch("feat/m", {
      base: "main",
      aheadBase: 2,
      mergedIntoBase: true,
    });
    expect(canSummarize(ok)).toBe(true);
    expect(canSummarize(branch("main", { aheadBase: 3 }))).toBe(false);
    expect(canSummarize(branch("feat/0", { base: "main" }))).toBe(false);
    expect(canSummarize(merged)).toBe(false);
    expect(
      canSummarize(branch("feat/e", { base: "main", aheadBase: 1, head: "" })),
    ).toBe(false);
  });

  it("skips branches when disabled or when head already has a state", () => {
    const b1 = branch("2o/local-model/step-8", {
      base: "feat/x",
      aheadBase: 1,
      head: "sha1",
      task: { planId: "local-model", step: 8, stepTitle: "T", done: false },
    });
    const b2 = branch("feat/p", { base: "main", aheadBase: 2, head: "sha2" });
    const b3 = branch("feat/e", { base: "main", aheadBase: 1, head: "sha3" });
    const b4 = branch("feat/n", { base: "main", aheadBase: 1, head: "sha4" });
    const snaps = [snap("", b1, b2, b3, b4)];

    expect(branchesToSummarize("p1", snaps, [plan], new Map(), false)).toEqual(
      [],
    );
    const existing = new Map<string, SummaryView>([
      [
        summaryId(b1.name, "sha1"),
        view(b1.name, "sha1", "done", { text: "X" }),
      ],
      [summaryId(b2.name, "sha2"), view(b2.name, "sha2", "pending")],
      [
        summaryId(b3.name, "sha3"),
        view(b3.name, "sha3", "error", { error: "fail" }),
      ],
      [summaryId(b4.name, "sha4"), view(b4.name, "sha4", "none")],
    ]);
    const reqs = branchesToSummarize("p1", snaps, [plan], existing, true);
    expect(reqs.map((r) => [r.branch, r.headSha])).toEqual([
      ["feat/n", "sha4"],
    ]);

    // A new commit (different head SHA) triggers a new summary request.
    const moved = branch(b1.name, { ...b1, head: "sha1-next" });
    const next = branchesToSummarize(
      "p1",
      [snap("", moved)],
      [plan],
      existing,
      true,
    );
    expect(next).toEqual([
      {
        projectId: "p1",
        repo: "",
        branch: b1.name,
        base: "feat/x",
        headSha: "sha1-next",
        stepTitle: "Show summaries",
        stepTask: "Render branch summaries.",
        planId: "local-model",
        step: 8,
      },
    ]);
  });

  it("builds keys and single requests cleanly", () => {
    const b = branch("feat/a", { base: "main", aheadBase: 1, head: "h1" });
    const m = branch("feat/m", {
      base: "main",
      aheadBase: 1,
      mergedIntoBase: true,
    });
    expect(summaryKeysFor("p1", [snap("sub", b, m)])).toEqual([
      { projectId: "p1", repo: "sub", branch: "feat/a", headSha: "h1" },
    ]);
    expect(buildSummaryRequest("p1", "sub", m, [plan])).toBeNull();
  });

  it("formats pending, done and short error display states", () => {
    expect(summaryDisplay(undefined).kind).toBe("none");
    expect(summaryDisplay(view("b", "h", "pending"))).toMatchObject({
      kind: "pending",
      text: "Summarizing…",
    });
    const done = view("b", "h", "done", { text: "Dodano.", model: "qwen" });
    expect(summaryDisplay(done)).toEqual({
      kind: "done",
      text: "Dodano.",
      title: "Dodano.\n(qwen)",
      model: "qwen",
    });
    const longErr = "x".repeat(120) + "\nsecond line";
    expect(shortSummaryError(longErr).length).toBe(80);
    expect(shortSummaryError(longErr).endsWith("…")).toBe(true);
    const err = view("b", "h", "error", { error: "Model missing" });
    expect(summaryDisplay(err)).toEqual({
      kind: "error",
      text: "Model missing",
      title: "Model missing",
      model: null,
    });
  });
});
