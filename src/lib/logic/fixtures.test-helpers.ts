import type { Plan, PlanStep, SessionInfo } from "$lib/types";

export const step = (id: number, p: Partial<PlanStep> = {}): PlanStep => ({
  id,
  title: `Step ${id}`,
  task: "do it",
  agentId: "gemini-neon",
  effort: null,
  dependsOn: [],
  files: [],
  verify: null,
  skills: [],
  modes: {},
  done: false,
  doneInBranch: false,
  ...p,
});

export const plan = (steps: PlanStep[]): Plan => ({
  id: "login",
  slug: "login",
  repo: "",
  file: ".tasks/login.plan.json",
  title: "Login",
  status: "ready",
  targetBranch: "main",
  goal: "",
  notes: "",
  steps,
  checks: [],
  markers: [],
  errors: [],
  warnings: [],
  modifiedMs: 0,
});

export const task = (
  stepNo: number,
  status: SessionInfo["status"],
): SessionInfo => ({
  id: `s${stepNo}`,
  projectId: "p1",
  agentId: "gemini-neon",
  provider: "antigravity",
  kind: "task",
  planId: "login",
  step: stepNo,
  cwd: "C:/wt",
  branch: null,
  effort: null,
  skills: { states: {}, modes: {} },
  conversationId: null,
  hasHistory: true,
  status,
  exitCode: null,
  startedAtMs: 0,
  title: "x",
});
