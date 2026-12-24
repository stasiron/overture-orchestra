import { describe, expect, it } from "vitest";
import type { OpenSession, RestoreResult } from "$lib/types";
import {
  groupByProject,
  restoreHeadline,
  restoreSummary,
  selectedSessions,
  sessionMeta,
  skippedResults,
} from "./restore";

function session(over: Partial<OpenSession> = {}): OpenSession {
  return {
    sessionId: "s-1",
    projectId: "p-1",
    agentId: "claude-sonnet",
    provider: "claude",
    kind: "manual",
    planId: null,
    step: null,
    cwd: "C:/repo",
    branch: null,
    title: "Claude Sonnet",
    conversationId: "conv-1",
    hasHistory: true,
    effort: null,
    skills: { states: {}, modes: {} },
    closedAtMs: 1000,
    ...over,
  };
}

describe("restoreSummary", () => {
  it("returns empty string for no sessions", () => {
    expect(restoreSummary([])).toBe("");
    expect(restoreHeadline([])).toBe("");
  });

  it("uses singular for 1 session in 1 project", () => {
    const items = [session()];
    expect(restoreSummary(items)).toBe("1 session in 1 project");
    expect(restoreHeadline(items)).toBe(
      "1 session in 1 project was open when 2O closed.",
    );
  });

  it("formats 5 sessions in 2 projects", () => {
    const items = [
      session({ sessionId: "1", projectId: "p-1" }),
      session({ sessionId: "2", projectId: "p-1" }),
      session({ sessionId: "3", projectId: "p-1" }),
      session({ sessionId: "4", projectId: "p-2" }),
      session({ sessionId: "5", projectId: "p-2" }),
    ];
    expect(restoreSummary(items)).toBe("5 sessions in 2 projects");
    expect(restoreHeadline(items)).toBe(
      "5 sessions in 2 projects were open when 2O closed.",
    );
  });
});

describe("groupByProject", () => {
  it("groups sessions by project and sorts alphabetically", () => {
    const items = [
      session({ sessionId: "1", projectId: "p-b", title: "B1" }),
      session({ sessionId: "2", projectId: "p-a", title: "A1" }),
      session({ sessionId: "3", projectId: "p-b", title: "B2" }),
      session({ sessionId: "4", projectId: "p-gone", title: "G1" }),
    ];
    const projects = [
      { id: "p-b", name: "Zeta" },
      { id: "p-a", name: "Alpha" },
    ];
    const groups = groupByProject(items, projects);
    expect(groups.map((g) => g.projectName)).toEqual([
      "Alpha",
      "Unknown project",
      "Zeta",
    ]);
    expect(groups[0].items.map((i) => i.title)).toEqual(["A1"]);
    expect(groups[1].items.map((i) => i.title)).toEqual(["G1"]);
    expect(groups[2].items.map((i) => i.title)).toEqual(["B1", "B2"]);
  });
});

describe("skippedResults and selectedSessions", () => {
  it("keeps only failed results", () => {
    const results: RestoreResult[] = [
      { title: "A", ok: true, message: "" },
      { title: "B", ok: false, message: "Folder no longer exists" },
    ];
    expect(skippedResults(results)).toEqual([results[1]]);
  });

  it("filters sessions by selected ids", () => {
    const a = session({ sessionId: "a" });
    const b = session({ sessionId: "b" });
    expect(selectedSessions([a, b], new Set(["b"]))).toEqual([b]);
  });

  it("formats secondary session metadata", () => {
    expect(sessionMeta(session({ step: 7, branch: "2o/x/step-7" }))).toBe(
      "Step 7 · 2o/x/step-7",
    );
    expect(sessionMeta(session({ kind: "shell", agentId: null }))).toBe(
      "PowerShell",
    );
  });
});
