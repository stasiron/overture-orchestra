import { describe, expect, it } from "vitest";
import type { SessionInfo, SessionKind, SessionStatus } from "$lib/types";
import { HOLD_MESSAGE, runHold } from "./runHold";

const s = (
  projectId: string,
  kind: SessionKind,
  status: SessionStatus,
): SessionInfo => ({
  id: `${projectId}-${kind}-${status}`,
  projectId,
  agentId: null,
  provider: null,
  kind,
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
  startedAtMs: 0,
  title: "t",
});

describe("runHold", () => {
  it("holds while the project's orchestrator is running", () => {
    expect(runHold([s("p1", "orchestrator", "running")], "p1")).toBe(
      HOLD_MESSAGE,
    );
  });

  it("ignores waiting or exited orchestrators, other projects and other kinds", () => {
    const list = [
      s("p1", "orchestrator", "waiting"),
      s("p1", "orchestrator", "exited"),
      s("p2", "orchestrator", "running"),
      s("p1", "task", "running"),
    ];
    expect(runHold(list, "p1")).toBeNull();
    expect(runHold(list, null)).toBeNull();
  });
});
