// What is folded into an icon and where the stacks and the robot stand (contract, point 7).
import {
  EDGE,
  GAP,
  overlaps,
  place,
  ROBOT,
  stackBox,
  stacksTouch,
  type Box,
  type Size,
  type Spot,
} from "./buddyPosition";
import { cornerOf, hold, robotBox, type Held } from "./buddySpots";
import type { Bubble } from "./learnEngine";

// Estimates for a knocking bubble, an icon and the menu.
const KNOCK = { width: 280, height: 40 };
const ICON = 32;
const MENU = { width: 260, height: 185 };
/** The limits from BuddyBubble.svelte. */
const OPEN = { width: 320, heightPart: 0.45 };
const NONE = { width: 0, height: 0 };

export interface Seen {
  win: Size;
  /** The anchor of a bubble on screen; null = not there. */
  box: (bubble: Bubble) => Box | null;
  /** The focused field and the terminal cursors. */
  cursors: Box[];
  /** What is marked `data-learn-avoid`. */
  buttons: Box[];
  typing: boolean;
}

export interface Stack {
  /** The anchor; "" = the corner, shared by all hidden anchors. */
  key: string;
  items: { bubble: Bubble; folded: boolean }[];
  spot: Spot;
  size: Size;
  /** A terminal's stack stays inside its card; null = no card. */
  max: Size | null;
}

export function layout(
  bubbles: Bubble[],
  current: Bubble | undefined,
  seen: Seen,
  held: Held,
  menu: boolean,
  strollX: number | null,
): { stacks: Stack[]; robot: Spot } {
  const { win, cursors, buttons, typing } = seen;
  const openSize = { width: OPEN.width, height: OPEN.heightPart * win.height };
  // The current one first: the others of its place join it, not the other way round.
  const groups = new Map<string, Bubble[]>();
  for (const b of [...bubbles].sort((b) => (b.id === current?.id ? -1 : 0))) {
    const key = seen.box(b) ? b.anchor! : "";
    groups.set(key, [...(groups.get(key) ?? []), b]);
  }
  const isCard = (key: string) => key.startsWith("session.");
  const stacks: Stack[] = [];
  const avoid = [...cursors, ...buttons];
  // Cards first: nothing else may be put on what stands in their corners.
  for (const [key, list] of [...groups].sort(
    ([a], [b]) => Number(isCard(b)) - Number(isCard(a)),
  )) {
    const box = seen.box(list[0]);
    const card = isCard(key) ? box : null;
    const corner = card && cornerOf(card, buttons);
    const max = card && {
      width: card.width - 2 * EDGE,
      height: Math.max(ROBOT, corner!.y - GAP - card.top),
    };
    const fit = (s: Size) =>
      max
        ? {
            width: Math.min(s.width, max.width),
            height: Math.min(s.height, max.height),
          }
        : s;
    const folded = (b: Bubble) => {
      if (b.id !== current?.id) return true;
      if (!b.anchor?.startsWith("session.")) return false;
      // A terminal's matter never covers what is typed, and only opens over a cursor
      // when the human asks for it.
      if (typing) return true;
      if (b.open) return false;
      if (!corner) return true;
      const knock = stackBox(corner, fit(KNOCK));
      return cursors.some((c) => overlaps(c, knock));
    };
    const items = list.map((bubble) => ({ bubble, folded: folded(bubble) }));
    const full = items.find((i) => !i.folded);
    const size = fit(
      full
        ? full.bubble.open
          ? openSize
          : KNOCK
        : { width: ICON * items.length, height: ICON },
    );
    const spot =
      corner ??
      hold(
        held,
        key,
        [box, win, size],
        typing || !!full?.bubble.open,
        size,
        avoid,
        () => place(box, size, win, avoid),
      );
    const stack = { key, items, spot, size, max };
    // Neighbours, e.g. two tabs, share one stack, or one would cover the other.
    const near =
      !card && stacks.find((s) => !s.max && stacksTouch(s, { spot, size }));
    if (near) near.items.push(...items);
    else stacks.push(stack);
    if (card) avoid.push(robotBox(spot), stackBox(spot, size));
  }
  const by = stacks.find((s) =>
    s.items.some((i) => i.bubble.id === current?.id),
  );
  const size = menu ? MENU : NONE;
  const robot =
    by?.spot ??
    hold(held, "robot", [strollX, win, size], typing || menu, size, avoid, () =>
      place(null, size, win, avoid, strollX),
    );
  return { stacks, robot };
}
