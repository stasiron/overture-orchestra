import type { SessionInfo, UsageReport } from "$lib/types";
import type { SessionSummary } from "$lib/types-history";
import { formatSeconds } from "./stats";

export interface StepRun {
  sessionId: string;
  startedMs: number;
  /** Null while it runs, or when 2O was closed before it ended. */
  endedMs: number | null;
  live: boolean;
}

/** The step's live session, else its most recent one from the history. */
export function lastRun(
  planId: string,
  step: number,
  sessions: SessionInfo[],
  history: SessionSummary[],
): StepRun | null {
  const live = sessions.find(
    (s) =>
      s.kind === "task" &&
      s.planId === planId &&
      s.step === step &&
      s.status !== "exited",
  );
  if (live)
    return {
      sessionId: live.id,
      startedMs: live.startedAtMs,
      endedMs: null,
      live: true,
    };
  const past = history
    .filter((h) => h.planId === planId && h.step === step)
    .sort((a, b) => b.startedMs - a.startedMs)[0];
  return past
    ? {
        sessionId: past.sessionId,
        startedMs: past.startedMs,
        endedMs: past.endedMs,
        live: false,
      }
    : null;
}

/** 950 → "950", 17402 → "17k", 1250000 → "1.3M". */
export function formatTokens(n: number): string {
  if (n < 1000) return String(n);
  if (n < 1_000_000) return `${Math.round(n / 1000)}k`;
  return `${(n / 1_000_000).toFixed(1)}M`;
}

/** "12 min · 17k in / 3k out"; parts that are unknown are left out. */
export function runText(
  run: StepRun,
  report: UsageReport | undefined,
  now: number,
): string {
  const end = run.endedMs ?? (run.live ? now : null);
  const parts: string[] = [];
  if (end !== null) parts.push(formatSeconds((end - run.startedMs) / 1000));
  const input = report?.inputTokens;
  const output = report?.outputTokens;
  if (input || output)
    parts.push(
      `${formatTokens(input ?? 0)} in / ${formatTokens(output ?? 0)} out`,
    );
  return parts.join(" · ");
}
