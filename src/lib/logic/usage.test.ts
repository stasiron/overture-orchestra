import { describe, expect, it } from "vitest";
import type { UsageReport } from "$lib/types";
import {
  groupLabel,
  latestLimits,
  leftPct,
  level,
  promptCost,
  resetText,
  tokens,
} from "./usage";

const report = (at: number, used: number | null): UsageReport => ({
  sessionId: `s${at}`,
  conversationId: null,
  contextUsedPct: 10,
  contextSize: 200000,
  fiveHour: used === null ? null : { usedPct: used, resetsAtMs: null },
  sevenDay: null,
  atMs: at,
});

describe("usage", () => {
  it("turns used into left", () => {
    expect(leftPct(42.4)).toBe(58);
    expect(leftPct(120)).toBe(0);
    expect(leftPct(null)).toBeNull();
  });

  it("counts the last prompt's cost", () => {
    const cost = (costUsd: number, turnStartUsd: number | null) =>
      promptCost({ ...report(1, null), costUsd, turnStartUsd });
    expect(cost(1.5, 1)).toBe(0.5);
    expect(cost(0.25, 1)).toBe(0.25);
    expect(cost(1.5, null)).toBeNull();
  });

  it("levels", () => {
    expect([level(80), level(30), level(10)]).toEqual([
      "ok",
      "low",
      "critical",
    ]);
  });

  it("takes limits from the newest report that has them", () => {
    const l = latestLimits([report(1, 10), report(3, null), report(2, 50)]);
    expect(l?.fiveHour?.usedPct).toBe(50);
    expect(latestLimits([report(1, null)])).toBeNull();
  });

  it("describes reset times", () => {
    const now = 1_000_000;
    expect(resetText(now + 134 * 60000, now)).toBe("resets in 2h 14m");
    expect(resetText(now + (3 * 1440 + 250) * 60000, now)).toBe(
      "resets in 3d 4h",
    );
    expect(resetText(now + 5 * 60000, now)).toBe("resets in 5m");
    expect(resetText(now - 1, now)).toBeNull();
  });

  it("formats token counts", () => {
    expect([tokens(200000), tokens(1000000), tokens(1500000)]).toEqual([
      "200k",
      "1M",
      "1.5M",
    ]);
  });
});

describe("groupLabel", () => {
  it("shortens agy group names", () => {
    expect(groupLabel("Gemini Models")).toBe("Gemini");
    expect(groupLabel("Claude and GPT models")).toBe("Claude & GPT");
  });
});
