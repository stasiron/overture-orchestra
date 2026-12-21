import type { BranchInfo, RepoSnapshot } from "$lib/types";
import { miniState, type MiniState } from "./gitMini";

export const MAX_TREE_ROWS = 14;
const STEP_BRANCH = /^2o\/(.+)\/step-(\d+)$/;

export interface TreeRow {
  key: string;
  depth: number;
  /** Last child of its parent (drawn with └─ instead of ├─). */
  last: boolean;
  name: string;
  /** null for the repo's default branch (the root). */
  state: MiniState | null;
  title: string;
}

export interface MiniTree {
  rows: TreeRow[];
  /** Rows cut off by the row limit. */
  more: number;
}

/** `2o/<slug>/step-N` becomes `slug/step-N`, other names stay as they are. */
export function shortName(branch: string): string {
  const m = STEP_BRANCH.exec(branch);
  return m ? `${m[1]}/step-${m[2]}` : branch;
}

interface Node {
  b: BranchInfo;
  kids: Node[];
  shown: boolean;
}

function build(snap: RepoSnapshot): Node[] {
  const nodes = new Map<string, Node>();
  for (const b of snap.branches)
    if (b.name !== snap.defaultBranch)
      nodes.set(b.name, { b, kids: [], shown: false });
  const roots: Node[] = [];
  for (const n of nodes.values()) {
    const parent = n.b.base ? nodes.get(n.b.base) : undefined;
    // A base loop would hide both branches, so attach to the root instead.
    let cycle = false;
    let p = parent;
    for (let i = 0; p && i <= nodes.size; i++) {
      if (p === n) {
        cycle = true;
        break;
      }
      p = p.b.base ? nodes.get(p.b.base) : undefined;
    }
    (parent && !cycle ? parent.kids : roots).push(n);
  }
  const mark = (n: Node): boolean => {
    const own = miniState(n.b) !== null;
    const kid = n.kids.map(mark).some(Boolean);
    n.shown = own || kid;
    return n.shown;
  };
  roots.forEach(mark);
  return roots;
}

/** One tree per repo: default branch as root, branches under their base. */
export function miniTree(snaps: RepoSnapshot[]): MiniTree {
  const all: TreeRow[] = [];
  for (const snap of snaps) {
    const roots = build(snap).filter((n) => n.shown);
    if (!roots.length) continue;
    const prefix = snap.repo ? `${snap.repo}: ` : "";
    all.push({
      key: `${snap.repo}|${snap.defaultBranch}`,
      depth: 0,
      last: true,
      name: prefix + snap.defaultBranch,
      state: null,
      title: `${snap.defaultBranch} (default branch)`,
    });
    const walk = (list: Node[], depth: number) => {
      const shown = list.filter((n) => n.shown);
      shown.forEach((n, i) => {
        const st = miniState(n.b);
        all.push({
          key: `${snap.repo}|${n.b.name}`,
          depth,
          last: i === shown.length - 1,
          name: shortName(n.b.name),
          state: st ? st.state : null,
          title: st ? `${n.b.name}: ${st.label}` : n.b.name,
        });
        walk(n.kids, depth + 1);
      });
    };
    walk(roots, 1);
  }
  return {
    rows: all.slice(0, MAX_TREE_ROWS),
    more: Math.max(0, all.length - MAX_TREE_ROWS),
  };
}

/** Box-drawing prefix (`├─`, `└─`, `│ `) for each row from `miniTree`. */
export function treePrefixes(rows: TreeRow[]): string[] {
  const open: boolean[] = [];
  return rows.map((row) => {
    if (row.depth === 0) {
      open.length = 0;
      return "";
    }
    let out = "";
    for (let d = 1; d < row.depth; d++) out += open[d] ? "│ " : "  ";
    out += row.last ? "└─" : "├─";
    open[row.depth] = !row.last;
    return out;
  });
}
