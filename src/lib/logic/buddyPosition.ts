// Where the robot and its bubbles stand. Pure geometry, in window pixels.

export const ROBOT = 48;
export const GAP = 6;
export const EDGE = 8;

export interface Box {
  left: number;
  top: number;
  width: number;
  height: number;
}

export interface Size {
  width: number;
  height: number;
}

export interface Spot {
  x: number;
  y: number;
  /** The bubbles open upwards. */
  up: boolean;
  /** The bubbles are right-aligned with the robot. */
  end: boolean;
}

/** The part of `box` inside `by`; null when nothing is left, e.g. a hidden element. */
export function clip(box: Box, by: Box): Box | null {
  const left = Math.max(box.left, by.left);
  const top = Math.max(box.top, by.top);
  const width = Math.min(box.left + box.width, by.left + by.width) - left;
  const height = Math.min(box.top + box.height, by.top + by.height) - top;
  return width > 0 && height > 0 ? { left, top, width, height } : null;
}

export function overlaps(a: Box, b: Box): boolean {
  return (
    a.left < b.left + b.width &&
    b.left < a.left + a.width &&
    a.top < b.top + b.height &&
    b.top < a.top + a.height
  );
}

function inside(value: number, max: number): number {
  return Math.max(EDGE, Math.min(value, max - ROBOT - EDGE));
}

/** x, y and, inside a panel, whether the bubbles should open upwards. */
type Candidate = [number, number, boolean?];

function spotAt([x, y, inward]: Candidate, stack: Size, win: Size): Spot {
  const at = { x: inside(x, win.width), y: inside(y, win.height) };
  const roomAbove = at.y >= stack.height + GAP;
  const up =
    inward === undefined || (inward && !roomAbove)
      ? at.y > (win.height - ROBOT) / 2
      : inward;
  return { ...at, up, end: at.x > win.width / 2 };
}

export function stackBox(spot: Spot, stack: Size): Box {
  return {
    left: spot.end ? spot.x + ROBOT - stack.width : spot.x,
    top: spot.up ? spot.y - GAP - stack.height : spot.y + ROBOT + GAP,
    ...stack,
  };
}

type Placed = { spot: Spot; size: Size };

export function stacksTouch(a: Placed, b: Placed): boolean {
  return overlaps(stackBox(a.spot, a.size), stackBox(b.spot, b.size));
}

/** By the edge of a small element; inside a panel, so it is not read as the neighbour's. */
function around(a: Box, win: Size): Candidate[] {
  const right = a.left + a.width;
  const bottom = a.top + a.height;
  const beside: [number, number][] = [
    [a.left, bottom + GAP],
    [a.left, a.top - ROBOT - GAP],
    [right + GAP, a.top],
    [a.left - ROBOT - GAP, a.top],
  ];
  const fits = beside.filter(
    ([x, y]) =>
      x >= 0 && y >= 0 && x + ROBOT <= win.width && y + ROBOT <= win.height,
  );
  const within: Candidate[] = [
    [right - ROBOT - EDGE, bottom - ROBOT - EDGE, true],
    // Above the buttons of an ended terminal.
    [right - ROBOT - EDGE, bottom - 2 * (ROBOT + EDGE), true],
    [right - ROBOT - EDGE, a.top + EDGE, false],
    [a.left + EDGE, bottom - ROBOT - EDGE, true],
  ];
  const panel = a.width >= 3 * ROBOT && a.height >= 3 * ROBOT;
  return panel ? within : [...fits, ...within];
}

/**
 * `anchor` null = hidden or unknown: the bottom right corner, or `strollX` on the
 * bottom edge. `avoid`: the focused field, terminal cursors, buttons.
 */
export function place(
  anchor: Box | null,
  stack: Size,
  win: Size,
  avoid: Box[],
  strollX: number | null = null,
): Spot {
  const [right, bottom] = [win.width, win.height];
  const corners: Candidate[] = [
    [right, bottom],
    [0, bottom],
    [right, 0],
    [0, 0],
  ];
  if (strollX !== null) corners.unshift([strollX, bottom]);
  const near = anchor ? around(anchor, win) : [];
  const spots = [...near, ...corners].map((at) => spotAt(at, stack, win));
  const free = (box: Box) => !avoid.some((a) => overlaps(a, box));
  const robotFree = (s: Spot) =>
    free({ left: s.x, top: s.y, width: ROBOT, height: ROBOT });
  return (
    spots.find((s) => robotFree(s) && free(stackBox(s, stack))) ??
    spots.find(robotFree) ??
    spots[0]
  );
}

/** CSS of the bubbles of a spot: anchored by the near edge, so their size is free. */
export function stackStyle(spot: Spot, win: Size): string {
  const x = spot.end
    ? `right: ${win.width - spot.x - ROBOT}px`
    : `left: ${spot.x}px`;
  const y = spot.up
    ? `bottom: ${win.height - spot.y + GAP}px`
    : `top: ${spot.y + ROBOT + GAP}px`;
  return `${x}; ${y}`;
}
