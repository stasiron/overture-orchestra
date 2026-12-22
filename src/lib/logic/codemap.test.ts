import { describe, expect, it } from "vitest";
import {
  commitsBehindLabel,
  formatAnalyzedAt,
  viewerSessionAlive,
  waitForViewer,
} from "./codemap";

describe("viewerSessionAlive", () => {
  it("is true only while the viewer session exists and has not exited", () => {
    const sessions = [
      { id: "a", status: "running" as const },
      { id: "b", status: "waiting" as const },
      { id: "c", status: "exited" as const },
    ];
    expect(viewerSessionAlive(sessions, "a")).toBe(true);
    expect(viewerSessionAlive(sessions, "b")).toBe(true);
    expect(viewerSessionAlive(sessions, "c")).toBe(false);
    expect(viewerSessionAlive(sessions, "missing")).toBe(false);
    expect(viewerSessionAlive(sessions, null)).toBe(false);
  });
});

describe("formatAnalyzedAt", () => {
  it("formats valid timestamps and keeps unparseable text", () => {
    const local = new Date(2026, 11, 21, 9, 5).toISOString();
    expect(formatAnalyzedAt(local)).toBe("2026-12-21 09:05");
    expect(formatAnalyzedAt("not-a-date")).toBe("not-a-date");
    expect(formatAnalyzedAt(null)).toBeNull();
  });
});

describe("commitsBehindLabel", () => {
  it("formats 0, singular, plural and unknown", () => {
    expect(commitsBehindLabel(null)).toBeNull();
    expect(commitsBehindLabel(0)).toBe("Up to date");
    expect(commitsBehindLabel(1)).toBe("1 commit behind");
    expect(commitsBehindLabel(7)).toBe("7 commits behind");
  });
});

describe("waitForViewer", () => {
  it("returns ok once the port responds", async () => {
    let clock = 0;
    let calls = 0;
    const result = await waitForViewer("http://127.0.0.1:4321/?token=x", {
      timeoutMs: 5_000,
      pollMs: 200,
      isAlive: () => true,
      now: () => clock,
      sleep: async (ms) => {
        clock += ms;
      },
      probe: async () => ++calls >= 3,
    });
    expect(result).toEqual({ ok: true });
    expect(calls).toBe(3);
    expect(clock).toBe(400);
  });

  it("stops immediately when the session closes during polling", async () => {
    let clock = 0;
    let alive = true;
    let calls = 0;
    const result = await waitForViewer("http://127.0.0.1:4321/?token=x", {
      timeoutMs: 60_000,
      pollMs: 500,
      isAlive: () => alive,
      now: () => clock,
      sleep: async (ms) => {
        clock += ms;
        if (calls >= 2) alive = false;
      },
      probe: async () => {
        calls++;
        return false;
      },
    });
    expect(result).toEqual({ ok: false, reason: "closed" });
    expect(calls).toBe(2);
  });

  it("returns closed if the session ended while a probe succeeded", async () => {
    let alive = true;
    const result = await waitForViewer("http://127.0.0.1:4321/?token=x", {
      isAlive: () => alive,
      probe: async () => {
        alive = false;
        return true;
      },
    });
    expect(result).toEqual({ ok: false, reason: "closed" });
  });

  it("times out after the configured limit", async () => {
    let clock = 0;
    let calls = 0;
    const result = await waitForViewer("http://127.0.0.1:4321/?token=x", {
      timeoutMs: 1_000,
      pollMs: 400,
      isAlive: () => true,
      now: () => clock,
      sleep: async (ms) => {
        clock += ms;
      },
      probe: async () => {
        calls++;
        return false;
      },
    });
    expect(result).toEqual({ ok: false, reason: "timeout" });
    expect(clock).toBe(1_000);
    expect(calls).toBe(4);
  });
});
