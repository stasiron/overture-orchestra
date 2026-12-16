import { describe, expect, it } from "vitest";
import type { AgentProfile, Plan, PlanStep, SessionInfo } from "$lib/types";
import { deriveStates, fileConflicts, groupByAgent, progress } from "./board";

const step = (number: number, p: Partial<PlanStep> = {}): PlanStep => ({
  number,
  title: `Step ${number}`,
  done: false,
  doneInBranch: false,
  agentId: "gemini",
  dependsOn: [],
  verify: null,
  files: [],
  ...p,
});

const plan = (steps: PlanStep[]): Plan => ({
  slug: "login",
  file: ".tasks/TODO-login.md",
  title: "Login",
  status: "IN_PROGRESS",
  targetBranch: "main",
  steps,
  handoff: null,
  warnings: [],
  modifiedMs: 0,
});

const task = (stepNo: number, status: SessionInfo["status"]): SessionInfo => ({
  id: `s${stepNo}`,
  projectId: "p1",
  agentId: "gemini",
  provider: "antigravity",
  kind: "task",
  planSlug: "login",
  step: stepNo,
  cwd: "C:/wt",
  branch: null,
  effort: null,
  conversationId: null,
  hasHistory: true,
  status,
  exitCode: null,
  startedAtMs: 0,
  title: "x",
});

const agent = (id: string): AgentProfile => ({
  id,
  label: id,
  provider: "claude",
  command: "x",
  args: [],
  instructionsArgs: null,
  color: "#fff",
  model: null,
  efforts: [],
  defaultEffort: null,
  useFor: "",
});

describe("deriveStates", () => {
  it("gives every state", () => {
    const p = plan([
      step(1, { done: true }),
      step(2, { doneInBranch: true }),
      step(3),
      step(4),
      step(5, { agentId: null }),
      step(6, { dependsOn: [1] }),
      step(7, { dependsOn: [2] }),
      step(8, { dependsOn: [9] }),
    ]);
    const s = deriveStates(p, [
      task(3, "running"),
      task(4, "waiting"),
      task(6, "exited"),
    ]);
    expect(s).toEqual({
      1: "done",
      2: "merge-pending",
      3: "running",
      4: "waiting",
      5: "unassigned",
      6: "ready",
      7: "blocked",
      8: "blocked",
    });
  });
});

describe("groupByAgent", () => {
  it("orders columns by config, then unknown, then unassigned", () => {
    const p = plan([
      step(1, { agentId: "ghost" }),
      step(2, { agentId: null }),
      step(3, { agentId: "gemini", done: true }),
      step(4, { agentId: "claude-sonnet" }),
    ]);
    const g = groupByAgent(p, deriveStates(p, []), [
      agent("claude-sonnet"),
      agent("gemini"),
    ]);
    expect(g.map((c) => c.agentId)).toEqual([
      "claude-sonnet",
      "gemini",
      "ghost",
      null,
    ]);
    expect(g[1].counts.done).toBe(1);
    expect(g[0].counts.ready).toBe(1);
  });
});

describe("fileConflicts", () => {
  it("warns about ready steps touching files of running steps", () => {
    const p = plan([
      step(1, { files: ["src/a.ts", "src/b.ts"] }),
      step(2, { files: ["src/b.ts"] }),
      step(3, { files: ["src/c.ts"] }),
    ]);
    expect(fileConflicts(p, deriveStates(p, [task(1, "running")]))).toEqual({
      2: [1],
    });
  });
});

describe("progress", () => {
  it("counts done steps", () => {
    expect(progress(plan([step(1, { done: true }), step(2)]))).toEqual({
      done: 1,
      total: 2,
    });
  });
});
