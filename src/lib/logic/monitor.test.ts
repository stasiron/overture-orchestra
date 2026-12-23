import { describe, expect, it } from "vitest";
import type { UsageSample } from "$lib/types-monitor";
import {
  MAX_SAMPLES,
  METRICS,
  addSample,
  barShares,
  formatValue,
  linePath,
  reading,
} from "./monitor";

const [gpu, vram] = METRICS;

const sample = (
  tsMs: number,
  gpuPct: number | null = 62,
  own: number | null = 55,
): UsageSample => ({
  tsMs,
  cpuPct: null,
  ramUsedMb: null,
  ramTotalMb: null,
  gpuPct,
  vramUsedMb: 8192,
  vramTotalMb: 16384,
  own: { cpuPct: null, ramMb: null, gpuPct: own, vramMb: 4096 },
});

describe("monitor", () => {
  it("keeps the last 150 samples", () => {
    let list: UsageSample[] = [];
    for (let i = 0; i <= MAX_SAMPLES; i++) list = addSample(list, sample(i));
    expect(list).toHaveLength(MAX_SAMPLES);
    expect(list[0].tsMs).toBe(1);
  });

  it("formats numbers and unknown values", () => {
    expect(formatValue(61.6, "pct")).toBe("62%");
    expect(formatValue(14746, "mb")).toBe("14.4 GB");
    expect(formatValue(null, "mb")).toBe("–");
    expect(reading(gpu, sample(0)).tip).toBe(
      "GPU: 62% in total, 55% by 2O, its agents and Ollama",
    );
    expect(reading(vram, sample(0)).tip).toContain("8.0 GB of 16.0 GB");
    expect(reading(gpu, undefined).total).toBe("–");
  });

  it("splits a bar without exceeding the total", () => {
    expect(barShares(vram, sample(0))).toEqual({ own: 25, rest: 25 });
    expect(barShares(gpu, sample(0, 40, 90))).toEqual({ own: 40, rest: 0 });
    expect(barShares(gpu, sample(0, 130, null))).toEqual({
      own: 0,
      rest: 100,
    });
    expect(barShares(gpu, sample(0, null, 10))).toEqual({ own: 0, rest: 0 });
  });

  it("breaks the line on missing values and long pauses", () => {
    const list = [
      sample(0, 0),
      sample(2000, 100),
      sample(4000, null),
      sample(6000, 50),
      sample(300000, 50),
    ];
    expect(linePath(list, gpu.total, gpu.max, 300, 100)).toBe(
      "M0.0 100.0h0L2.0 0.0M6.0 50.0h0M300.0 50.0h0",
    );
    expect(linePath([], gpu.total, gpu.max, 300, 100)).toBe("");
  });
});
