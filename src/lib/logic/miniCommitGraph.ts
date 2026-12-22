import type { GraphCommit } from "$lib/types";
import { edgePath, layoutGraph } from "./graphLayout";

export interface MiniDot {
  hash: string;
  x: number;
  y: number;
  /** Colour slot, `--lane-<color>`, the same as in the Git tab. */
  color: number;
  merge: boolean;
  /** A local branch ends here. */
  tip: boolean;
  refs: string[];
  /** Commit subject. */
  title: string;
}

export interface MiniCommitGraph {
  width: number;
  height: number;
  paths: { d: string; color: number }[];
  dots: MiniDot[];
}

const ROW_H = 20;
const LANE_W = 14;
const MAX_WIDTH = 260;

/** The Git tab's graph without text, for the newest `rows` commits. Lines to older commits run to
 *  the bottom edge. */
export function miniCommitGraph(
  commits: GraphCommit[],
  defaultHead?: string,
  rows = 16,
): MiniCommitGraph {
  const { nodes, edges } = layoutGraph(commits.slice(0, rows), defaultHead);
  if (!nodes.length) return { width: 0, height: 0, paths: [], dots: [] };

  // Lane 0 is reserved for the default branch, which may be older than the rows shown.
  const used = [
    ...nodes.map((n) => n.lane),
    ...edges.flatMap((e) => [e.fromLane, e.via, e.toLane]),
  ];
  const first = Math.min(...used);
  const lanes = Math.max(...used) - first + 1;
  const w = Math.min(LANE_W, MAX_WIDTH / lanes);

  return {
    width: lanes * w,
    height: nodes.length * ROW_H,
    paths: edges.map((e) => {
      const shifted = {
        ...e,
        fromLane: e.fromLane - first,
        via: e.via - first,
        toLane: e.toLane - first,
      };
      return { d: edgePath(shifted, w, ROW_H), color: e.color };
    }),
    dots: nodes.map((n, row) => ({
      hash: n.commit.hash,
      x: (n.lane - first) * w + w / 2,
      y: row * ROW_H + ROW_H / 2,
      color: n.color,
      merge: n.commit.parents.length > 1,
      tip: n.commit.refs.length > 0,
      refs: n.commit.refs,
      title: n.commit.subject,
    })),
  };
}
