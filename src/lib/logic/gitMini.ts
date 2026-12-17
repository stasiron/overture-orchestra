import type { BranchInfo, RepoSnapshot } from "$lib/types";

export type MiniState = "conflict" | "work" | "commits" | "merged";

export interface MiniBranch {
  repo: string;
  name: string;
  state: MiniState;
  /** "6 files", "2 commits", "conflict", "merged", "starting". */
  label: string;
}

const ORDER: MiniState[] = ["conflict", "work", "commits", "merged"];

export const MINI_COLORS: Record<MiniState, string> = {
  conflict: "var(--danger)",
  work: "var(--state-running)",
  commits: "var(--state-merge)",
  merged: "var(--state-done)",
};

const plural = (n: number, word: string) => `${n} ${word}${n === 1 ? "" : "s"}`;

/** Where one branch is, or null when there is nothing to show (no work, no commits). */
export function miniState(
  b: BranchInfo,
): { state: MiniState; label: string } | null {
  if (b.conflict.state === "conflicts" || b.conflictsWith.length)
    return { state: "conflict", label: "conflict" };
  if (b.mergedIntoBase) return { state: "merged", label: "merged" };
  if (b.uncommitted > 0)
    return { state: "work", label: plural(b.uncommitted, "file") };
  if (b.aheadBase > 0)
    return { state: "commits", label: plural(b.aheadBase, "commit") };
  if (b.worktreePath) return { state: "work", label: "starting" };
  return null;
}

/** Branches of a project worth a glance, most urgent first, at most `max`. */
export function miniBranches(snaps: RepoSnapshot[], max = 10): MiniBranch[] {
  const out: MiniBranch[] = [];
  for (const s of snaps)
    for (const b of s.branches) {
      if (b.name === s.defaultBranch) continue;
      const m = miniState(b);
      if (m) out.push({ repo: s.repo, name: b.name, ...m });
    }
  out.sort(
    (a, b) =>
      ORDER.indexOf(a.state) - ORDER.indexOf(b.state) ||
      a.name.localeCompare(b.name),
  );
  return out.slice(0, max);
}
