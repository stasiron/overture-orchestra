// Spots that keys do not move: a terminal's corner and things already put down.
import {
  EDGE,
  overlaps,
  ROBOT,
  stackBox,
  type Box,
  type Size,
  type Spot,
} from "./buddyPosition";

/** Where things were put the last time. */
export type Held = Map<string, { at: string; spot: Spot }>;

export const robotBox = (s: Spot) => ({
  left: s.x,
  top: s.y,
  width: ROBOT,
  height: ROBOT,
});

/** Stays put until its anchor, size or the window change or, unless `locked`, something
 * comes under it. */
export function hold(
  held: Held,
  key: string,
  at: unknown[],
  locked: boolean,
  size: Size,
  avoid: Box[],
  fresh: () => Spot,
): Spot {
  const stamp = JSON.stringify(at);
  const old = held.get(key);
  const free = (s: Spot) =>
    !avoid.some(
      (a) => overlaps(a, robotBox(s)) || overlaps(a, stackBox(s, size)),
    );
  if (old?.at === stamp && (locked || free(old.spot))) return old.spot;
  const spot = fresh();
  held.set(key, { at: stamp, spot });
  return spot;
}

/** The bottom right corner of a terminal's card. Only marked buttons lift it. */
export function cornerOf(card: Box, buttons: Box[]): Spot {
  const x = Math.max(card.left, card.left + card.width - ROBOT - EDGE);
  const y = card.top + card.height - ROBOT - EDGE;
  const spot = { x, y, up: true, end: true };
  const hit = buttons.find((b) => overlaps(b, robotBox(spot)));
  if (hit) spot.y = hit.top - ROBOT - EDGE;
  spot.y = Math.max(card.top, spot.y);
  return spot;
}
