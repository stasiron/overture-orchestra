import { describe, expect, it } from "vitest";
import {
  AUTO_FETCH_MS,
  MAX_FETCH_FAILURES,
  fetchStatusView,
  shortFetchError,
  shouldAutoFetch,
  type AutoFetchInput,
} from "./autoFetch";

const base = (over: Partial<AutoFetchInput> = {}): AutoFetchInput => ({
  hasProject: true,
  autoFetch: true,
  visible: true,
  running: false,
  failures: 0,
  lastAttemptMs: null,
  now: 1_000_000,
  ...over,
});

describe("shouldAutoFetch", () => {
  it("fetches immediately when a project opens for the first time", () => {
    expect(shouldAutoFetch(base())).toBe(true);
  });

  it("waits 5 minutes between attempts", () => {
    const now = 1_000_000;
    expect(shouldAutoFetch(base({ lastAttemptMs: now, now }))).toBe(false);
    expect(
      shouldAutoFetch(base({ lastAttemptMs: now - AUTO_FETCH_MS + 1, now })),
    ).toBe(false);
    expect(
      shouldAutoFetch(base({ lastAttemptMs: now - AUTO_FETCH_MS, now })),
    ).toBe(true);
  });

  it("respects project selection, setting, visibility and concurrency", () => {
    expect(shouldAutoFetch(base({ hasProject: false }))).toBe(false);
    expect(shouldAutoFetch(base({ autoFetch: false }))).toBe(false);
    expect(shouldAutoFetch(base({ visible: false }))).toBe(false);
    expect(shouldAutoFetch(base({ running: true }))).toBe(false);
  });

  it("pauses after 3 consecutive failures until reset", () => {
    expect(shouldAutoFetch(base({ failures: MAX_FETCH_FAILURES - 1 }))).toBe(
      true,
    );
    expect(shouldAutoFetch(base({ failures: MAX_FETCH_FAILURES }))).toBe(false);
    expect(shouldAutoFetch(base({ failures: MAX_FETCH_FAILURES + 2 }))).toBe(
      false,
    );
  });
});

describe("fetchStatusView", () => {
  it("formats age, progress and short errors", () => {
    expect(
      fetchStatusView({
        fetching: true,
        error: "old error",
        paused: false,
        lastFetchMs: 0,
        now: 60_000,
      }),
    ).toMatchObject({ text: "Fetching…", isError: false });

    const err = fetchStatusView({
      fetching: false,
      error: "git fetch failed: fatal: could not read Username\nline 2",
      paused: true,
      lastFetchMs: 0,
      now: 60_000,
    });
    expect(err).toMatchObject({
      text: "could not read Username",
      isError: true,
    });
    expect(err?.hint).toContain("paused after 3 errors");

    expect(
      fetchStatusView({
        fetching: false,
        error: null,
        paused: false,
        lastFetchMs: 0,
        now: 4 * 60_000,
      }),
    ).toMatchObject({ text: "Fetched 4 min ago", isError: false });

    expect(
      fetchStatusView({
        fetching: false,
        error: null,
        paused: false,
        lastFetchMs: null,
        now: 60_000,
      }),
    ).toBeNull();
  });

  it("clips long single-line errors", () => {
    const long = shortFetchError("git fetch failed: " + "x".repeat(80));
    expect(long.length).toBe(56);
    expect(long.endsWith("…")).toBe(true);
  });
});
