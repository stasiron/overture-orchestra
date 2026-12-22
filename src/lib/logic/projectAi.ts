import type { AgentProfile, Project } from "$lib/types";

export type TabId =
  "board" | "terminals" | "git" | "map" | "checks" | "deploy" | "history";

const ALL_TABS: readonly TabId[] = [
  "board",
  "terminals",
  "git",
  "map",
  "checks",
  "deploy",
  "history",
];

const NO_AI_TABS: readonly TabId[] = [
  "terminals",
  "git",
  "map",
  "checks",
  "deploy",
];

/** Tabs shown in the project bar. */
export function projectTabs(hideAi: boolean): readonly TabId[] {
  return hideAi ? NO_AI_TABS : ALL_TABS;
}

/** View to open (or fall back to) when AI views are hidden. */
export function defaultView(hideAi: boolean): TabId {
  return hideAi ? "git" : "board";
}

/** Keeps `view` when it is visible in the project, else falls back. */
export function visibleView(view: TabId, hideAi: boolean): TabId {
  return projectTabs(hideAi).includes(view) ? view : defaultView(hideAi);
}

/** Agents the UI may offer for `project` (`allowAgents` overrides hideAi, e.g. Map). */
export function visibleAgents(
  project: Pick<Project, "hideAi"> | null | undefined,
  agents: AgentProfile[],
  allowAgents = false,
): AgentProfile[] {
  if (project?.hideAi && !allowAgents) return [];
  return agents;
}
