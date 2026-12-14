import type { Project } from "$lib/types";

/** Alphabetical by name, case- and accent-insensitive. Does not mutate the input. */
export function sortProjects(projects: Project[]): Project[] {
  return [...projects].sort((a, b) =>
    a.name.localeCompare(b.name, undefined, { sensitivity: "base" }),
  );
}
