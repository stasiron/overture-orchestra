import { describe, expect, it } from "vitest";
import type { WorkStatus } from "$lib/types-git-work";
import type { GitAction } from "./gitCommands";
import * as ga from "./gitActions";

const REPO = "C:\\Code\\App";
const status = (patch: Partial<WorkStatus> = {}): WorkStatus => ({
  branch: "feat",
  upstream: "origin/feat",
  ahead: 0,
  behind: 0,
  files: [],
  merging: false,
  stashes: 0,
  headIsMerge: false,
  headHasParent: true,
  remotes: ["origin"],
  ...patch,
});
type P = Partial<WorkStatus>;
type S = ga.AgentSession[];
const st = (a: GitAction, p: P = {}, s: S = [], o?: ga.ActionOptions) =>
  ga.actionState(a, status(p), s, REPO, o);
const ok = (a: GitAction, p?: P, s?: S, o?: ga.ActionOptions) =>
  st(a, p, s, o).enabled;
const agent = (p: Partial<ga.AgentSession> = {}): ga.AgentSession => ({
  agentId: "claude-sonnet",
  status: "running",
  cwd: REPO,
  ...p,
});
const edited = {
  path: "a.ts",
  oldPath: null,
  staged: null,
  unstaged: "M",
  untracked: false,
  conflicted: false,
};

describe("gitActions", () => {
  it("disables repo actions without status, except clone", () => {
    expect(ga.actionState("clone", null, [], REPO).enabled).toBe(true);
    expect(ga.actionState("fetch", null, [], REPO).enabled).toBe(false);
    expect(ga.actionState("fetch", null, [], REPO).reason).toBeTruthy();
  });

  it("blocks branch, merge, undo and discard while an agent runs", () => {
    const running = [agent({ cwd: "c:/code/app/" })];
    const p = { ahead: 1, files: [edited] };
    const blocked =
      "switch newBranch mergeBase pull undoCommit revert discard".split(
        " ",
      ) as GitAction[];
    for (const a of blocked)
      expect(st(a, p, running)).toEqual({
        enabled: false,
        reason: ga.AGENT_BUSY,
      });
    expect(ok("fetch", p, running)).toBe(true);
    expect(ok("push", p, running)).toBe(true);
    const other = [
      agent({ cwd: "C:\\Code\\wt-1" }),
      agent({ status: "waiting" }),
      agent({ agentId: null }),
    ];
    expect(ok("switch", p, other)).toBe(true);
  });

  it("suggests Pull and merge when ahead and behind both exceed zero", () => {
    const d = { ahead: 2, behind: 1 };
    expect(ga.pullAction(status(d))).toBe("pullMerge");
    expect(ga.pullAction(status({ behind: 3 }))).toBe("pull");
    expect(ok("pull", d)).toBe(false);
    expect(st("pull", d).reason).toContain("Pull and merge");
    expect(ok("pullMerge", d)).toBe(true);
  });

  it("checks remote, upstream and counts for fetch, pull and push", () => {
    const noRem = { remotes: [], upstream: null };
    expect(ok("fetch", noRem)).toBe(false);
    expect(ok("push", noRem)).toBe(false);
    expect(ok("pull", { upstream: null })).toBe(false);
    expect(ok("push", { upstream: null })).toBe(true);
    expect(ok("push", { ahead: 0 })).toBe(false);
    expect(ok("push", { ahead: 1, behind: 1 })).toBe(false);
    expect(ok("push", { ahead: 2 })).toBe(true);
  });

  it("enforces undoCommit and revert rules", () => {
    expect(ok("undoCommit", { ahead: 1 })).toBe(true);
    expect(ok("undoCommit", { upstream: null })).toBe(true);
    expect(ok("undoCommit", { ahead: 0 })).toBe(false);
    expect(ok("undoCommit", { ahead: 1, headHasParent: false })).toBe(false);
    expect(ok("undoCommit", { ahead: 1, headIsMerge: true })).toBe(false);
    expect(ok("revert")).toBe(true);
    expect(ok("revert", { headIsMerge: true })).toBe(false);
    const noM = { isMergeCommit: false };
    const isM = { isMergeCommit: true };
    expect(ok("revert", { headIsMerge: true }, [], noM)).toBe(true);
    expect(ok("revert", {}, [], isM)).toBe(false);
  });

  it("handles merge state, detached HEAD and switch options", () => {
    const m = { merging: true };
    expect(ok("abortMerge", m)).toBe(true);
    expect(ok("abortMerge")).toBe(false);
    expect(ok("switch", m)).toBe(false);
    expect(ok("mergeBase", m)).toBe(false);
    const d = { branch: null };
    expect(ok("pull", d)).toBe(false);
    expect(ok("push", d)).toBe(false);
    expect(ok("switch", d)).toBe(true);
    const cur = { branch: { isCurrent: true, worktreePath: null } };
    const wt = { branch: { isCurrent: false, worktreePath: "C:\\wt\\1" } };
    expect(ok("switch", {}, [], cur)).toBe(false);
    expect(ok("switch", {}, [], wt)).toBe(false);
  });

  it("always opens the dialog for danger actions even with lessons off", () => {
    expect(ga.needsDialog("fetch", true)).toBe(true);
    expect(ga.needsDialog("fetch", false)).toBe(false);
    expect(ga.needsDialog("pull", false)).toBe(false);
    for (const a of ["abortMerge", "undoCommit", "discard"] as const)
      expect(ga.needsDialog(a, false)).toBe(true);
  });

  it("picks repoFolder, defaultRemote and mergeBaseTarget", () => {
    expect(ga.repoFolder("C:\\App\\", "")).toBe("C:\\App\\");
    expect(ga.repoFolder("C:\\App\\", "sub/lib")).toBe("C:\\App/sub/lib");
    expect(ga.defaultRemote(status({ remotes: ["up", "origin"] }))).toBe(
      "origin",
    );
    expect(ga.defaultRemote(status({ remotes: ["up"] }))).toBe("up");
    const m = {
      name: "main",
      upstream: "origin/main",
      upstreamGone: false,
      aheadUpstream: 0,
    };
    expect(ga.mergeBaseTarget({ base: "main" }, [m])).toBe("origin/main");
    expect(
      ga.mergeBaseTarget({ base: "main" }, [{ ...m, aheadUpstream: 2 }]),
    ).toBe("main");
    expect(ga.mergeBaseTarget({ base: null }, [])).toBeNull();
  });
});
