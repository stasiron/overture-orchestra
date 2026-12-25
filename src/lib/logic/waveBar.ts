import type { Plan, SessionInfo } from "$lib/types";
import type { TaskState } from "./board";
import { readyNow } from "./tree";
import type { WaveStatus } from "./waves";

/** The first wave that is not closed, when it is finished: the one to close now. */
export function waveToClose(waves: WaveStatus[]): WaveStatus | null {
  const open = waves.find((w) => !w.closed);
  return open?.finished ? open : null;
}

/** What the board saw of a wave last time (to notice the moment it closes). */
export interface WaveSeen {
  ids: string;
  closed: boolean;
}

export const seenOf = (waves: WaveStatus[]): WaveSeen[] =>
  waves.map((w) => ({ ids: w.stepIds.join(","), closed: w.closed }));

/** Waves that closed since `prev` (same steps, open before); nothing on the first look. */
export function newlyClosed(
  prev: WaveSeen[] | undefined,
  waves: WaveStatus[],
): WaveStatus[] {
  if (!prev) return [];
  return waves.filter((w) => {
    const p = prev[w.index];
    return w.closed && !!p && !p.closed && p.ids === w.stepIds.join(",");
  });
}

/** The first sentence of the first non-empty line (the orchestrator writes "Fala N: …" there). */
export function firstSentence(text: string): string {
  const line = text.split(/\r?\n/).find((l) => l.trim()) ?? "";
  const t = line.trim();
  return t.match(/^.*?[.!?](?=\s|$)/)?.[0] ?? t;
}

const list = (ids: number[]) => ids.map((id) => `#${id}`).join(", ");

/** The notice (and system notification) for a wave that just closed. */
export function waveClosedText(
  plan: Plan,
  wave: WaveStatus,
  states: Record<number, TaskState>,
): string {
  const ready = readyNow(plan, states).map((s) => s.id);
  const steps = `step${wave.stepIds.length === 1 ? "" : "s"} ${list(wave.stepIds)}`;
  const target = plan.targetBranch ?? "the base branch";
  const head = `Wave ${wave.index + 1} closed: ${steps} merged into ${target}. Ready now: ${ready.length ? list(ready) : "none"}.`;
  const note = firstSentence(plan.notes);
  return note ? `${head}\n${note}` : head;
}

/** An orchestrator started with "Close wave" for one wave. */
export interface Closing {
  sessionId: string;
  wave: number;
  /** It stopped (waits for the human or exited) and the branches were read again since. */
  stopped: boolean;
}

/** Terminals opened by "Close wave" that the next "Close wave" of the plan closes
 *  without asking: their wave is closed and they are not working. */
export function staleClosers(
  opened: Closing[],
  waves: WaveStatus[],
  sessions: SessionInfo[],
): string[] {
  return closedOnes(opened, waves, sessions)
    .filter((s) => s.status !== "running")
    .map((s) => s.id);
}

/** The terminal behind "Close orchestrator" at the closed-wave notice: the latest one. */
export function closerToOffer(
  opened: Closing[],
  waves: WaveStatus[],
  sessions: SessionInfo[],
): SessionInfo | undefined {
  return closedOnes(opened, waves, sessions).at(-1);
}

/** Still open terminals of "Close wave" runs whose wave is closed, oldest first. */
function closedOnes(
  opened: Closing[],
  waves: WaveStatus[],
  sessions: SessionInfo[],
): SessionInfo[] {
  return opened
    .filter((c) => waves[c.wave]?.closed)
    .flatMap((c) => sessions.filter((s) => s.id === c.sessionId));
}

/** The orchestrator is not working: it waits for the human, exited or its terminal was closed. */
export function closingStopped(c: Closing, sessions: SessionInfo[]): boolean {
  return sessions.find((s) => s.id === c.sessionId)?.status !== "running";
}

/** Shown when the "Close wave" orchestrator stopped and its wave is still open. */
export function closingWarning(
  c: Closing | undefined,
  waves: WaveStatus[],
): string | null {
  if (!c?.stopped || waves[c.wave]?.closed !== false) return null;
  return `Orchestrator stopped, but wave ${c.wave + 1} is not closed — check its terminal`;
}
