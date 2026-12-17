import type { RepoSnapshot } from "$lib/types";

/** The repository to open first: the one with the most step branches (`2o/*`), else the project folder. */
export function pickRepo(snaps: RepoSnapshot[]): string {
  const steps = (s: RepoSnapshot) =>
    s.branches.filter((b) => b.name.startsWith("2o/")).length;
  const best = [...snaps].sort((a, b) => steps(b) - steps(a))[0];
  return best && steps(best) > 0 ? best.repo : "";
}

/** "project" for the project folder, else the submodule path. */
export const repoLabel = (repo: string) => repo || "project";
