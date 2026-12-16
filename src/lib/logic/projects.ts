import type { Project } from "$lib/types";

/** Alphabetical by name, case- and accent-insensitive. Does not mutate the input. */
export function sortProjects(projects: Project[]): Project[] {
  return [...projects].sort((a, b) =>
    a.name.localeCompare(b.name, undefined, { sensitivity: "base" }),
  );
}

export type MainScreen = "settings" | "now" | "project" | "choose" | "welcome";

/** What the main area shows: settings, the selected project, a hint to pick one, or the first-run welcome. */
export function mainScreen(
  view: "project" | "settings" | "now",
  projectCount: number,
  hasSelection: boolean,
): MainScreen {
  if (view === "settings") return "settings";
  if (view === "now") return "now";
  if (hasSelection) return "project";
  return projectCount > 0 ? "choose" : "welcome";
}

export const notGitNotice = (name: string) =>
  `"${name}" is not a git repository. Plans, worktrees and git views will not work for it.`;
