// When the robot speaks (contract, point 7). Time and state come in as arguments.
import type {
  Concept,
  LearnEvent,
  LearningConfig,
  LearningPack,
  Progress,
} from "$lib/types-learning";

export const PRESENT_MS = 60_000;
export const GAP_MS = { often: 20_000, normal: 60_000, rare: 300_000 };

/** full = `short` and `full`; short = `short`; text = only what happened. */
export type Level = "full" | "short" | "text";

export interface Bubble {
  id: string;
  event: string;
  projectId: string | null;
  anchor: string | null;
  concept: Concept;
  /** The reaction's text: what just happened. */
  text: string;
  important: boolean;
  level: Level;
  /** false = it only knocks. */
  open: boolean;
}

export interface EngineState {
  /** null = the mode is not active for the event's project. */
  pack: Pick<LearningPack, "concepts" | "reactions"> | null;
  config: Pick<LearningConfig, "frequency" | "mutedTopics">;
  progress: Progress["concepts"];
  present: boolean;
  nowMs: number;
  lastOrdinaryMs: number;
  quietUntilMs: number;
}

export function isPresent(
  window: { visible: boolean; focused: boolean; lastActiveMs: number },
  nowMs: number,
): boolean {
  const recent = nowMs - window.lastActiveMs <= PRESENT_MS;
  return window.visible && window.focused && recent;
}

/** null = silence. */
export function levelOf(
  entry: Progress["concepts"][string] | undefined,
  important: boolean,
): Level | null {
  const seen = entry?.seen ?? 0;
  if (!entry?.known && seen < 3) return seen === 0 ? "full" : "short";
  return important ? "text" : null;
}

export function decide(
  event: LearnEvent,
  s: EngineState,
): Omit<Bubble, "id"> | null {
  for (const r of s.pack?.reactions ?? []) {
    if (r.event !== event.name) continue;
    const concept = s.pack?.concepts.find((c) => c.id === r.concept);
    if (!concept || s.config.mutedTopics.includes(concept.topic)) continue;
    const important = r.important === true;
    const level = levelOf(s.progress[concept.id], important);
    if (!level) continue;
    // Ordinary ones are dropped, never queued.
    const gap = s.nowMs - s.lastOrdinaryMs < GAP_MS[s.config.frequency];
    if (!important && (!s.present || s.nowMs < s.quietUntilMs || gap)) continue;
    const { projectId, anchor } = event;
    return {
      ...{ event: event.name, projectId, anchor, concept },
      ...{ text: r.text, important, level, open: false },
    };
  }
  return null;
}
