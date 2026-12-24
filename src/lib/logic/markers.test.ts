import { describe, expect, it } from "vitest";
import type { PlanMarker } from "$lib/types-plans";
import type { TaskState } from "./board";
import { activeMarkers, markerState, markersAfterWave } from "./markers";
import type { WaveStatus } from "./waves";

const wave = (
  index: number,
  stepIds: number[],
  closed: boolean,
): WaveStatus => ({
  index,
  stepIds,
  finished: closed,
  closed,
});

const marker = (
  afterWave: number,
  text = "STOP",
  color: PlanMarker["color"] = "red",
): PlanMarker => ({ afterWave, text, color });

describe("markersAfterWave", () => {
  it("returns all markers for the given 1-based wave in order", () => {
    const list = [
      marker(1, "First", "red"),
      marker(2, "Second", "blue"),
      marker(1, "Also first", "yellow"),
    ];
    expect(markersAfterWave(list, 1).map((m) => m.text)).toEqual([
      "First",
      "Also first",
    ]);
    expect(markersAfterWave(list, 2).map((m) => m.text)).toEqual(["Second"]);
    expect(markersAfterWave(list, 3)).toEqual([]);
  });
});

describe("markerState", () => {
  it("is upcoming until every wave up to afterWave is closed", () => {
    const waves = [
      wave(0, [1], true),
      wave(1, [2], false),
      wave(2, [3], false),
    ];
    const states: Record<number, TaskState> = {
      1: "done",
      2: "ready",
      3: "blocked",
    };
    expect(markerState(marker(2), waves, states)).toBe("upcoming");
    expect(markerState(marker(1), waves, states)).toBe("now");
  });

  it("is upcoming when an earlier wave is still open even if afterWave is closed", () => {
    const waves = [wave(0, [1], false), wave(1, [2], true)];
    const states: Record<number, TaskState> = { 1: "running", 2: "done" };
    expect(markerState(marker(2), waves, states)).toBe("upcoming");
  });

  it("becomes passed once any step in a later wave starts or finishes", () => {
    const waves = [
      wave(0, [1], true),
      wave(1, [2], false),
      wave(2, [3], false),
    ];
    for (const st of ["running", "waiting", "merge-pending", "done"] as const) {
      const states: Record<number, TaskState> = {
        1: "done",
        2: st,
        3: "blocked",
      };
      expect(markerState(marker(1), waves, states), st).toBe("passed");
    }
    const laterWave: Record<number, TaskState> = {
      1: "done",
      2: "ready",
      3: "running",
    };
    expect(markerState(marker(1), waves, laterWave)).toBe("passed");
  });

  it("is now after the last wave when all waves are closed", () => {
    const waves = [wave(0, [1], true), wave(1, [2], true)];
    const states: Record<number, TaskState> = { 1: "done", 2: "done" };
    expect(markerState(marker(2), waves, states)).toBe("now");
    expect(markerState(marker(1), waves, states)).toBe("passed");
  });

  it("returns upcoming for out-of-range markers or empty waves", () => {
    expect(markerState(marker(0), [wave(0, [1], true)], { 1: "done" })).toBe(
      "upcoming",
    );
    expect(markerState(marker(3), [wave(0, [1], true)], { 1: "done" })).toBe(
      "upcoming",
    );
    expect(markerState(marker(1), [], {})).toBe("upcoming");
  });
});

describe("activeMarkers", () => {
  it("keeps multiple active markers on the same wave", () => {
    const waves = [wave(0, [1], true), wave(1, [2], false)];
    const states: Record<number, TaskState> = { 1: "done", 2: "ready" };
    const list = [
      marker(1, "Install", "yellow"),
      marker(1, "Smoke test", "red"),
      marker(2, "Release", "green"),
    ];
    expect(activeMarkers(list, waves, states).map((m) => m.text)).toEqual([
      "Install",
      "Smoke test",
    ]);
  });
});
