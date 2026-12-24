import type { PlanMarker } from "$lib/types-plans";
import type { TaskState } from "./board";
import type { WaveStatus } from "./waves";

export type MarkerState = "upcoming" | "now" | "passed";

const STARTED_STATES: ReadonlySet<TaskState> = new Set([
  "done",
  "merge-pending",
  "running",
  "waiting",
]);

/** Markers placed immediately after the given 1-based wave number. */
export function markersAfterWave(
  markers: PlanMarker[],
  waveNumber: number,
): PlanMarker[] {
  return markers.filter((m) => m.afterWave === waveNumber);
}

/** State of a stop marker:
 *  - `upcoming`: at least one wave up to `afterWave` is not yet closed;
 *  - `now`: all waves up to `afterWave` are closed and no later wave step has started
 *    (or the marker is after the last wave);
 *  - `passed`: all waves up to `afterWave` are closed and a later wave step is done,
 *    running, waiting, or ready to merge. */
export function markerState(
  marker: PlanMarker,
  waves: WaveStatus[],
  states: Record<number, TaskState>,
): MarkerState {
  const n = marker.afterWave;
  if (n < 1 || waves.length === 0 || n > waves.length) return "upcoming";
  const allClosedUpTo = waves.slice(0, n).every((w) => w.closed);
  if (!allClosedUpTo) return "upcoming";
  const laterStarted = waves
    .slice(n)
    .some((w) => w.stepIds.some((id) => STARTED_STATES.has(states[id])));
  return laterStarted ? "passed" : "now";
}

/** Markers whose state is currently `now` (shown as banners above the board). */
export function activeMarkers(
  markers: PlanMarker[],
  waves: WaveStatus[],
  states: Record<number, TaskState>,
): PlanMarker[] {
  return markers.filter((m) => markerState(m, waves, states) === "now");
}
