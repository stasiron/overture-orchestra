import type { BranchInfo } from "$lib/types";

export interface TreeRow {
  branch: BranchInfo;
  depth: number;
  /** Under the "No base" group (base unknown or not a local branch). */
  orphan: boolean;
}

/** Branches as rows of a tree: each under its base; the default branch is the root.
 *  Children sorted by name; branches whose base is unknown go to the "No base" group. */
export function buildTree(
  branches: BranchInfo[],
  defaultBranch: string,
): TreeRow[] {
  const names = new Set(branches.map((b) => b.name));
  const children = new Map<string, BranchInfo[]>();
  const orphans: BranchInfo[] = [];
  for (const b of branches) {
    if (b.name === defaultBranch) continue;
    if (b.base && names.has(b.base) && b.base !== b.name) {
      children.set(b.base, [...(children.get(b.base) ?? []), b]);
    } else orphans.push(b);
  }
  const byName = (a: BranchInfo, b: BranchInfo) => a.name.localeCompare(b.name);
  const rows: TreeRow[] = [];
  const seen = new Set<string>();
  const walk = (b: BranchInfo, depth: number, orphan: boolean) => {
    if (seen.has(b.name)) return;
    seen.add(b.name);
    rows.push({ branch: b, depth, orphan });
    for (const c of (children.get(b.name) ?? []).sort(byName))
      walk(c, depth + 1, orphan);
  };
  const root = branches.find((b) => b.name === defaultBranch);
  if (root) walk(root, 0, false);
  for (const o of orphans.sort(byName)) walk(o, 0, true);
  // Bases that point at each other in a loop are never reached from a root.
  for (const b of branches.filter((x) => !seen.has(x.name)).sort(byName))
    walk(b, 0, true);
  return rows;
}
