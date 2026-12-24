import { describe, expect, it } from "vitest";
import type { TaskState } from "./board";
import { plan, step } from "./fixtures.test-helpers";
import { branch } from "./git.test-helpers";
import { closeWavePrompt, waveStatus } from "./waves";

const p = () => plan([step(1), step(2), step(3, { dependsOn: [1, 2] })]);
const st = (a: TaskState, b: TaskState, c: TaskState = "blocked") => ({
  1: a,
  2: b,
  3: c,
});

describe("waveStatus", () => {
  it("splits the plan into waves", () => {
    const w = waveStatus(p(), st("running", "done"));
    expect(w.map((x) => x.stepIds)).toEqual([[1, 2], [3]]);
    expect(w[0].finished).toBe(false);
  });

  it("is finished when steps are done or ready to merge", () => {
    const w = waveStatus(p(), st("merge-pending", "done"));
    expect(w[0]).toMatchObject({ finished: true, closed: false });
  });

  it("is not finished while a step waits or runs", () => {
    expect(waveStatus(p(), st("waiting", "done"))[0].finished).toBe(false);
  });

  it("is closed when every step is done and merged", () => {
    const b = {
      1: branch("2o/login/step-1", { mergedIntoBase: true }),
    };
    const w = waveStatus(p(), st("done", "done"), b);
    expect(w[0]).toMatchObject({ finished: true, closed: true });
    expect(w[1].closed).toBe(false);
  });

  it("is not closed for a step marked done without a merge", () => {
    const b = { 1: branch("2o/login/step-1", { aheadBase: 2 }) };
    // the board derives such a step as merge-pending
    const w = waveStatus(p(), st("merge-pending", "done"), b);
    expect(w[0]).toMatchObject({ finished: true, closed: false });
    const forced = waveStatus(p(), st("done", "done"), b);
    expect(forced[0].closed).toBe(false);
  });

  it("has no finished wave in a draft plan", () => {
    const d = { ...p(), status: "draft" as const };
    const w = waveStatus(d, st("done", "done", "done"));
    expect(w.every((x) => !x.finished && !x.closed)).toBe(true);
  });
});

describe("closeWavePrompt", () => {
  it("is one Polish line naming steps and target", () => {
    const wave = waveStatus(p(), st("done", "done"))[0];
    const s = closeWavePrompt(p(), wave);
    expect(s).not.toContain("\n");
    expect(s).toContain("falę 1");
    expect(s).toContain("#1 (`2o/login/step-1`)");
    expect(s).toContain("`main`");
    expect(s).toContain("Fala 1: …");
  });

  const prompt = (level?: "auto" | "off" | "high") =>
    closeWavePrompt(p(), waveStatus(p(), st("done", "done"))[0], {}, level);

  it("asks for a review at the chosen level", () => {
    expect(prompt()).toContain("(poziom: auto)");
    expect(prompt("auto")).toContain("(poziom: auto)");
    expect(prompt("high")).toContain("(poziom: high)");
    expect(prompt("off")).toContain("Nie rób osobnego przeglądu kodu");
    expect(prompt("off")).not.toContain("poziom:");
  });

  it("orders merge, verify, review, fixes, done and commit", () => {
    const s = prompt("high");
    const at = [
      "scal gałęzie",
      "`verify`",
      "przegląd scalonej fali",
      "Popraw",
      '"done": true',
      "zrób commit",
    ].map((part) => s.indexOf(part));
    expect(at).not.toContain(-1);
    expect(at).toEqual([...at].sort((a, b) => a - b));
  });
});
