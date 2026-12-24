import { describe, expect, it } from "vitest";
import type { SessionInfo, SessionStatus } from "$lib/types";
import {
  groupByProject,
  sessionsByProject,
  upsertSession,
  waitingCount,
} from "./sessions";

const s = (
  id: string,
  projectId: string,
  status: SessionStatus = "running",
  startedAtMs = 0,
): SessionInfo => ({
  id,
  projectId,
  agentId: null,
  provider: null,
  kind: "shell",
  planId: null,
  step: null,
  cwd: "C:/p",
  branch: null,
  effort: null,
  skills: { states: {}, modes: {} },
  conversationId: null,
  hasHistory: false,
  status,
  exitCode: null,
  startedAtMs,
  title: "PowerShell",
});

describe("sessionsByProject", () => {
  it("groups by project in start order", () => {
    const g = sessionsByProject([
      s("b", "p1", "running", 2),
      s("a", "p1", "running", 1),
      s("c", "p2"),
    ]);
    expect(g.p1.map((x) => x.id)).toEqual(["a", "b"]);
    expect(g.p2.map((x) => x.id)).toEqual(["c"]);
  });
});

describe("waitingCount", () => {
  it("counts only waiting sessions of the project", () => {
    const list = [
      s("a", "p1", "waiting"),
      s("b", "p1"),
      s("c", "p2", "waiting"),
    ];
    expect(waitingCount(list, "p1")).toBe(1);
    expect(waitingCount(list, "p3")).toBe(0);
  });
});

describe("upsertSession", () => {
  it("replaces an existing session and appends a new one", () => {
    const list = [s("a", "p1")];
    expect(upsertSession(list, s("a", "p1", "exited"))[0].status).toBe(
      "exited",
    );
    expect(upsertSession(list, s("b", "p1")).length).toBe(2);
    expect(list.length).toBe(1);
  });
});

describe("groupByProject", () => {
  it("follows the project order and skips empty projects", () => {
    const list = [s("a", "p2"), s("b", "p1")];
    const projects = [{ id: "p1" }, { id: "p3" }, { id: "p2" }];
    const groups = groupByProject(list, projects);
    expect(groups.map((g) => g.project.id)).toEqual(["p1", "p2"]);
    expect(groups[1].sessions[0].id).toBe("a");
  });
});
