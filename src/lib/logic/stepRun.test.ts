import { describe, expect, it } from "vitest";
import type { SessionInfo, UsageReport } from "$lib/types";
import type { SessionSummary } from "$lib/types-history";
import { formatTokens, lastRun, runText } from "./stepRun";

const live = {
  id: "live",
  kind: "task",
  planId: "p",
  step: 2,
  status: "waiting",
  startedAtMs: 1_000,
} as SessionInfo;
const past = (id: string, startedMs: number, endedMs: number | null) =>
  ({
    sessionId: id,
    planId: "p",
    step: 1,
    startedMs,
    endedMs,
  }) as SessionSummary;

describe("step runs", () => {
  it("prefers the live session, else the latest past one", () => {
    expect(lastRun("p", 2, [live], [])?.sessionId).toBe("live");
    const h = [past("a", 1, 5), past("b", 10, 70_010)];
    expect(lastRun("p", 1, [live], h)?.sessionId).toBe("b");
    expect(lastRun("p", 3, [live], h)).toBeNull();
  });

  it("formats time and tokens", () => {
    expect(formatTokens(950)).toBe("950");
    expect(formatTokens(17_402)).toBe("17k");
    expect(formatTokens(1_250_000)).toBe("1.3M");
    const run = lastRun("p", 1, [], [past("b", 10_000, 80_000)])!;
    const r = { inputTokens: 17_402, outputTokens: 37 } as UsageReport;
    expect(runText(run, r, 0)).toBe("1 min · 17k in / 37 out");
    expect(runText(run, undefined, 0)).toBe("1 min");
    const running = lastRun("p", 2, [live], [])!;
    expect(runText(running, undefined, 46_000)).toBe("45 s");
    const unknown = lastRun("p", 1, [], [past("c", 0, null)])!;
    expect(runText(unknown, undefined, 9)).toBe("");
  });
});
