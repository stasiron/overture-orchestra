import type { GraphCommit } from "$lib/types";

export interface GraphNode {
  commit: GraphCommit;
  lane: number;
  /** Colour slot of the lane (0 = the default branch). */
  color: number;
}

/** A child → parent line: leaves the child's lane, runs down `via`, joins the parent's lane.
 *  A parent outside the list runs to the bottom (`to` = number of rows). */
export interface GraphEdge {
  from: number;
  to: number;
  fromLane: number;
  via: number;
  toLane: number;
  color: number;
}

export interface GraphLayout {
  nodes: GraphNode[];
  edges: GraphEdge[];
  lanes: number;
}

export const LANE_COLORS = 8;

/** Lanes for commits listed newest first, children before parents. Lane 0 is kept for the default
 *  branch, so its first-parent history is one straight line and other branches fork off it. */
export function layoutGraph(
  commits: GraphCommit[],
  defaultHead?: string,
): GraphLayout {
  const lanes: (string | null)[] = defaultHead ? [defaultHead] : [];
  const colors: number[] = defaultHead ? [0] : [];
  let nextColor = defaultHead ? 1 : 0;
  const alloc = (hash: string) => {
    let i = lanes.indexOf(null);
    if (i < 0) i = lanes.push(null) - 1;
    lanes[i] = hash;
    colors[i] = nextColor++ % LANE_COLORS;
    return i;
  };
  const nodes: GraphNode[] = [];
  const edges: GraphEdge[] = [];
  const waiting = new Map<string, GraphEdge[]>();
  let width = lanes.length;

  commits.forEach((c, row) => {
    let lane = lanes.indexOf(c.hash);
    if (lane < 0) lane = alloc(c.hash);
    lanes.forEach((h, j) => {
      if (h === c.hash && j !== lane) lanes[j] = null;
    });
    nodes.push({ commit: c, lane, color: colors[lane] });
    for (const e of waiting.get(c.hash) ?? [])
      Object.assign(e, { to: row, toLane: lane });
    waiting.delete(c.hash);
    const color = colors[lane];
    c.parents.forEach((p, i) => {
      let via = lane;
      if (i === 0) lanes[lane] = p;
      else via = lanes.indexOf(p) >= 0 ? lanes.indexOf(p) : alloc(p);
      const e = {
        from: row,
        to: -1,
        fromLane: lane,
        via,
        toLane: via,
        color: i === 0 ? color : colors[via],
      };
      edges.push(e);
      waiting.set(p, [...(waiting.get(p) ?? []), e]);
    });
    if (c.parents.length === 0) lanes[lane] = null;
    width = Math.max(width, lanes.length);
  });
  for (const e of edges) if (e.to < 0) e.to = commits.length;
  return { nodes, edges, lanes: width };
}

/** SVG path of an edge; lanes are `w` wide and rows `h` high. */
export function edgePath(e: GraphEdge, w: number, h: number): string {
  const x = (lane: number) => lane * w + w / 2;
  const y = (row: number) => row * h + h / 2;
  const [x1, y1, xv, x2, y2] = [
    x(e.fromLane),
    y(e.from),
    x(e.via),
    x(e.toLane),
    y(e.to),
  ];
  const bend = (ax: number, ay: number, bx: number, by: number) =>
    ax === bx
      ? ` L${bx},${by}`
      : ` C${ax},${ay + h / 2} ${bx},${by - h / 2} ${bx},${by}`;
  if (e.to - e.from <= 1) return `M${x1},${y1}` + bend(x1, y1, x2, y2);
  return (
    `M${x1},${y1}` +
    bend(x1, y1, xv, y1 + h) +
    ` L${xv},${y2 - h}` +
    bend(xv, y2 - h, x2, y2)
  );
}
