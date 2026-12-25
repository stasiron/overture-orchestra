import { describe, expect, it } from "vitest";
import { plan, step, task } from "./fixtures.test-helpers";
import * as wb from "./waveBar";
import type { WaveStatus } from "./waves";

const wave = (index: number, ids: number[], finished = false, closed = false) =>
  ({ index, stepIds: ids, finished, closed }) as WaveStatus;

describe("waveToClose", () => {
  it("is the first open wave when it is finished", () => {
    expect(
      wb.waveToClose([wave(0, [1], true, true), wave(1, [2], true)]),
    ).toMatchObject({ index: 1 });
  });

  it("is nothing while the first open wave works or all are closed", () => {
    expect(wb.waveToClose([wave(0, [1]), wave(1, [2], true)])).toBeNull();
    expect(wb.waveToClose([wave(0, [1], true, true)])).toBeNull();
  });
});

describe("newlyClosed", () => {
  it("finds a wave that was open and is closed now", () => {
    const prev = wb.seenOf([wave(0, [1, 2], true)]);
    const now = [wave(0, [1, 2], true, true)];
    expect(wb.newlyClosed(prev, now).map((w) => w.index)).toEqual([0]);
  });

  it("says nothing on the first look or when the wave changed", () => {
    expect(wb.newlyClosed(undefined, [wave(0, [1], true, true)])).toEqual([]);
    const prev = wb.seenOf([wave(0, [1, 2])]);
    expect(wb.newlyClosed(prev, [wave(0, [1], true, true)])).toEqual([]);
    const closed = wb.seenOf([wave(0, [1], true, true)]);
    expect(wb.newlyClosed(closed, [wave(0, [1], true, true)])).toEqual([]);
  });
});

describe("firstSentence", () => {
  it("takes the first sentence of the first line", () => {
    expect(wb.firstSentence("\nFala 1: v1.2 scalone. Gotowe: 3.\nReszta")).toBe(
      "Fala 1: v1.2 scalone.",
    );
    expect(wb.firstSentence("Bez kropki")).toBe("Bez kropki");
    expect(wb.firstSentence("")).toBe("");
  });
});

describe("waveClosedText", () => {
  const p = {
    ...plan([step(1, { done: true }), step(2, { dependsOn: [1] })]),
    notes: "Fala 1: krok 1 scalony. Dalej krok 2.",
  };

  it("names steps, target, ready steps and the note", () => {
    const s = wb.waveClosedText(p, wave(0, [1], true, true), {
      1: "done",
      2: "ready",
    });
    expect(s).toBe(
      "Wave 1 closed: step #1 merged into main. Ready now: #2.\nFala 1: krok 1 scalony.",
    );
  });

  it("says none when nothing is ready", () => {
    const q = { ...p, notes: "", targetBranch: null };
    const s = wb.waveClosedText(q, wave(0, [1, 3], true, true), {
      2: "blocked",
    });
    expect(s).toBe(
      "Wave 1 closed: steps #1, #3 merged into the base branch. Ready now: none.",
    );
  });
});

describe("closing", () => {
  const c: wb.Closing = { sessionId: "s1", wave: 0, stopped: false };

  it("is stopped when its session waits, exited or is gone", () => {
    expect(wb.closingStopped(c, [task(1, "running")])).toBe(false);
    expect(wb.closingStopped(c, [task(1, "waiting")])).toBe(true);
    expect(wb.closingStopped(c, [task(1, "exited")])).toBe(true);
    expect(wb.closingStopped(c, [])).toBe(true);
  });

  it("warns only when stopped and the wave is open", () => {
    const open = [wave(0, [1], true)];
    expect(wb.closingWarning(c, open)).toBeNull();
    expect(wb.closingWarning({ ...c, stopped: true }, open)).toBe(
      "Orchestrator stopped, but wave 1 is not closed — check its terminal",
    );
    expect(
      wb.closingWarning({ ...c, stopped: true }, [wave(0, [1], true, true)]),
    ).toBeNull();
    expect(wb.closingWarning(undefined, open)).toBeNull();
  });
});

describe("closers", () => {
  const opened = [1, 2, 3].map((n) => ({
    sessionId: `s${n}`,
    wave: n - 1,
    stopped: false,
  }));
  const waves = [
    wave(0, [1], true, true),
    wave(1, [2], true, true),
    wave(2, [3], true),
  ];

  it("closes idle ones of closed waves only", () => {
    const sessions = [
      task(1, "waiting"),
      task(2, "running"),
      task(3, "exited"),
    ];
    expect(wb.staleClosers(opened, waves, sessions)).toEqual(["s1"]);
    expect(wb.staleClosers(opened, waves, [])).toEqual([]);
  });

  it("offers the latest still open one of a closed wave", () => {
    const sessions = [
      task(1, "exited"),
      task(2, "running"),
      task(3, "waiting"),
    ];
    expect(wb.closerToOffer(opened, waves, sessions)?.id).toBe("s2");
    expect(
      wb.closerToOffer(opened, waves, [task(3, "waiting")]),
    ).toBeUndefined();
  });
});
