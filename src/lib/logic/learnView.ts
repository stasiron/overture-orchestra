import type { Concept, Progress, Topic } from "$lib/types-learning";

export const TOPIC_ORDER: Topic[] = [
  "git",
  "agents",
  "terminal",
  "technology",
  "prompts",
];

export const TOPIC_LABELS: Record<Topic, string> = {
  git: "Git",
  agents: "Agents",
  terminal: "Terminal",
  technology: "Technology",
  prompts: "Prompts",
};

export type ConceptState = "new" | "seen" | "known";

export interface ConceptCounts {
  total: number;
  new: number;
  seen: number;
  known: number;
}

export interface ConceptItem {
  concept: Concept;
  state: ConceptState;
  seen: number;
}

export interface TopicGroup {
  topic: Topic;
  label: string;
  items: ConceptItem[];
  counts: ConceptCounts;
}

export function conceptState(
  progress: Progress | null,
  conceptId: string,
): ConceptState {
  const entry = progress?.concepts[conceptId];
  if (entry?.known) return "known";
  if ((entry?.seen ?? 0) > 0) return "seen";
  return "new";
}

export function countConcepts(
  concepts: Concept[],
  progress: Progress | null,
): ConceptCounts {
  const counts: ConceptCounts = {
    total: concepts.length,
    new: 0,
    seen: 0,
    known: 0,
  };
  for (const c of concepts) {
    counts[conceptState(progress, c.id)] += 1;
  }
  return counts;
}

function matchesQuery(concept: Concept, needle: string): boolean {
  if (!needle) return true;
  const label = TOPIC_LABELS[concept.topic] ?? concept.topic;
  return [
    concept.title,
    concept.short,
    concept.full,
    concept.why,
    concept.example,
    concept.topic,
    label,
  ].some((part) => part.toLowerCase().includes(needle));
}

export function groupConcepts(
  concepts: Concept[],
  progress: Progress | null,
  query: string,
): TopicGroup[] {
  const needle = query.trim().toLowerCase();
  const buckets = new Map<Topic, ConceptItem[]>();
  for (const c of concepts) {
    if (!matchesQuery(c, needle)) continue;
    const item: ConceptItem = {
      concept: c,
      state: conceptState(progress, c.id),
      seen: progress?.concepts[c.id]?.seen ?? 0,
    };
    const list = buckets.get(c.topic);
    if (list) list.push(item);
    else buckets.set(c.topic, [item]);
  }
  const groups: TopicGroup[] = [];
  for (const topic of TOPIC_ORDER) {
    const items = buckets.get(topic);
    if (!items || items.length === 0) continue;
    const counts: ConceptCounts = {
      total: items.length,
      new: 0,
      seen: 0,
      known: 0,
    };
    for (const item of items) counts[item.state] += 1;
    groups.push({ topic, label: TOPIC_LABELS[topic], items, counts });
  }
  return groups;
}

export function sortLog(log: Progress["log"]): Progress["log"] {
  return [...log].sort((a, b) => b.atMs - a.atMs);
}

export function conceptTitleMap(concepts: Concept[]): Record<string, string> {
  const out: Record<string, string> = {};
  for (const c of concepts) out[c.id] = c.title;
  return out;
}

export function formatLogTime(atMs: number): string {
  if (!Number.isFinite(atMs) || atMs <= 0) return "";
  return new Date(atMs).toLocaleString(undefined, {
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  });
}

export function toggleMutedTopic(muted: Topic[], topic: Topic): Topic[] {
  return muted.includes(topic)
    ? muted.filter((t) => t !== topic)
    : [...muted, topic];
}
