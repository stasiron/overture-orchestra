import { describe, expect, it } from "vitest";
import type { AgentStats, SessionSummary } from "$lib/types-history";
import {
  filterSessions,
  formatSeconds,
  fromMs,
  options,
  outcome,
  rerunShare,
  sessionLength,
} from "./stats";

const s = (partial: Partial<SessionSummary>): SessionSummary => ({
  sessionId: "a",
  projectId: "p",
  agentId: "claude-sonnet",
  kind: "task",
  planId: "demo",
  step: 1,
  title: "t",
  startedMs: 1_000,
  endedMs: null,
  waits: 0,
  exitCode: null,
  ...partial,
});

describe("history stats", () => {
  it("formats lengths", () => {
    expect(formatSeconds(45)).toBe("45 s");
    expect(formatSeconds(12 * 60 + 5)).toBe("12 min");
    expect(formatSeconds(3600 + 5 * 60)).toBe("1 h 05 min");
    expect(formatSeconds(-3)).toBe("0 s");
    expect(fromMs(7, 10 * 86_400_000)).toBe(3 * 86_400_000);
  });

  it("measures live, ended and unknown sessions", () => {
    expect(sessionLength(s({ endedMs: 61_000 }), false, 0)).toBe("1 min");
    expect(sessionLength(s({}), true, 31_000)).toBe("30 s");
    expect(sessionLength(s({}), false, 31_000)).toBe("—");
  });

  it("names outcomes", () => {
    expect(outcome(s({}), true)).toBe("running");
    expect(outcome(s({}), false)).toBe("closed with 2O");
    expect(outcome(s({ endedMs: 2, exitCode: 0 }), false)).toBe("finished");
    expect(outcome(s({ endedMs: 2, exitCode: 1 }), false)).toBe("exit code 1");
    expect(outcome(s({ endedMs: 2 }), false)).toBe("ended");
  });

  it("filters and lists options", () => {
    const list = [
      s({ sessionId: "1" }),
      s({ sessionId: "2", agentId: "claude-opus", planId: "x" }),
      s({ sessionId: "3", agentId: null, planId: null }),
    ];
    expect(filterSessions(list, { agentId: "", planId: "" })).toHaveLength(3);
    expect(
      filterSessions(list, { agentId: "claude-opus", planId: "" }).map(
        (x) => x.sessionId,
      ),
    ).toEqual(["2"]);
    expect(options(list, "agentId")).toEqual(["claude-opus", "claude-sonnet"]);
    expect(options(list, "planId")).toEqual(["demo", "x"]);
  });

  it("shows the rerun share", () => {
    const a = { sessions: 4, reruns: 1 } as AgentStats;
    expect(rerunShare(a)).toBe("25%");
    expect(rerunShare({ ...a, sessions: 0 })).toBe("—");
  });
});
