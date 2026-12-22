import { describe, expect, it } from "vitest";
import type { AgentProfile } from "$lib/types";
import { deriveStates, fileConflicts, groupByAgent, progress } from "./board";
import { plan, step, task } from "./fixtures.test-helpers";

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
  enabled: true,
  disabledEfforts: [],
});

describe("deriveStates", () => {
  it("gives every state", () => {
    const p = plan([
      step(1, { done: true }),
      step(2, { doneInBranch: true }),
      step(3),
      step(4),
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
      6: "ready",
      7: "blocked",
      8: "blocked",
    });
  });
  it("keeps a done-in-branch step running while its agent works", () => {
    const p = plan([step(1, { doneInBranch: true })]);
    expect(deriveStates(p, [task(1, "running")])).toEqual({ 1: "running" });
    expect(deriveStates(p, [task(1, "waiting")])).toEqual({
      1: "merge-pending",
    });
    expect(deriveStates(p, [])).toEqual({ 1: "merge-pending" });
  });
  it("starts nothing in a draft plan", () => {
    const p = { ...plan([step(1), step(2, { done: true })]), status: "draft" };
    expect(deriveStates(p, [])).toEqual({ 1: "blocked", 2: "done" });
  });
  it("ignores sessions of another plan", () => {
    const other = { ...task(1, "running"), planId: "party-games/login" };
    expect(deriveStates(plan([step(1)]), [other])).toEqual({ 1: "ready" });
  });
});

describe("groupByAgent", () => {
  it("orders by config, then unknown agents", () => {
    const p = plan([
      step(1, { agentId: "ghost" }),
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
