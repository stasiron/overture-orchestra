import { describe, expect, it } from "vitest";
import { branch } from "./git.test-helpers";
import {
  ago,
  distance,
  githubBadge,
  kindColor,
  prFor,
  upstreamText,
  workText,
} from "./gitLabels";

describe("git labels", () => {
  it("formats distances, upstreams and ages", () => {
    expect(distance(branch("a", { aheadBase: 3, behindBase: 1 }))).toBe(
      "+3 −1",
    );
    expect(distance(branch("a"))).toBe("");
    expect(upstreamText(branch("a"))).toBe("");
    expect(upstreamText(branch("a", { upstream: "origin/a" }))).toBe("in sync");
    expect(
      upstreamText(
        branch("a", { upstream: "o/a", aheadUpstream: 1, behindUpstream: 2 }),
      ),
    ).toBe("↑1 ↓2");
    expect(upstreamText(branch("a", { upstreamGone: true }))).toBe(
      "upstream gone",
    );
    expect(ago(0, 5 * 60000)).toBe("5 min ago");
    expect(ago(0, 3 * 3600000)).toBe("3 h ago");
    expect(ago(0, 4 * 86400000)).toBe("4 d ago");
  });
  it("picks colors and pull requests", () => {
    expect(kindColor("feat")).toBe("var(--kind-feat)");
    expect(kindColor("chore")).toBe("var(--kind-other)");
    expect(kindColor(null)).toBe("var(--kind-other)");
    const pr = {
      number: 1,
      title: "t",
      head: "a",
      base: "main",
      url: "u",
      checks: "none" as const,
    };
    expect(prFor(branch("a"), [pr])?.number).toBe(1);
  });
});

describe("workText", () => {
  it("names uncommitted work in progress", () => {
    expect(workText({ uncommitted: 0 })).toBe("");
    expect(workText({ uncommitted: 1 })).toBe("in progress · 1 file");
    expect(workText({ uncommitted: 6 })).toBe("in progress · 6 files");
  });
});

describe("githubBadge", () => {
  it("names the remote when connected and says what to do otherwise", () => {
    expect(githubBadge({ state: "connected", remote: "o/r" })).toMatchObject({
      text: "GitHub: o/r",
      ok: true,
    });
    expect(githubBadge({ state: "signedOut", remote: "o/r" }).hint).toContain(
      "gh auth login",
    );
    expect(githubBadge({ state: "noRemote", remote: null }).ok).toBe(false);
    expect(githubBadge({ state: "off", remote: "o/r" }).hint).toContain("o/r");
    expect(githubBadge(null).text).toContain("checking");
  });
});
