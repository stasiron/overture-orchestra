// The bubbles on screen: which stay, which one the robot stands by (contract, point 7).
import type { Bubble } from "./learnEngine";
import type { SessionInfo } from "$lib/types";

export const MAX_BUBBLES = 4;

/** Newest last. One ordinary at a time: it gives way only to a newer one at its own
 * anchor, and never while it is read; then the same list comes back. An unread warning
 * stays until the same event comes again. */
export function addBubble(bubbles: Bubble[], added: Bubble): Bubble[] {
  const busy = (b: Bubble) =>
    !b.important && (b.open || b.anchor !== added.anchor);
  if (!added.important && bubbles.some(busy)) return bubbles;
  const stays = (b: Bubble) =>
    b.anchor !== added.anchor ||
    (b.important && !b.open && b.event !== added.event);
  const next = [...bubbles.filter(stays), added];
  if (next.length <= MAX_BUBBLES) return next;
  const out = next.find((b) => !b.important) ?? next[0];
  return next.filter((b) => b !== out);
}

/** Important ones first, each group from the newest. */
export function visitOrder(bubbles: Bubble[]): Bubble[] {
  return [...bubbles]
    .reverse()
    .sort((a, b) => Number(b.important) - Number(a.important));
}

/** The one the robot stands by: the open one, else the one of `before`. On his own he
 * leaves it only for a newer important one. `visits` come in visit order. */
export function standBy(
  visits: Bubble[],
  before: string | undefined,
): Bubble | undefined {
  const open = visits.find((b) => b.open);
  if (open) return open;
  const [first] = visits;
  const held = visits.find((b) => b.id === before);
  // Ids only grow.
  const newer = first?.important && Number(first.id) > Number(held?.id);
  return held && !newer ? held : first;
}

export interface View {
  /** `tab.<TabId>` or `screen.<name>`. */
  name: string;
  projectId: string | null;
}

/** The human went to `view`: bubbles about another one go; unread warnings wait. */
export function inView(bubbles: Bubble[], view: View): Bubble[] {
  const about = ({ anchor, event, projectId }: Bubble) => {
    if (anchor?.startsWith("session."))
      return view.name === "tab.terminals" && view.projectId === projectId;
    if (anchor?.startsWith("tab."))
      return view.name === anchor && view.projectId === projectId;
    return view.name === event;
  };
  return bubbles.filter((b) => (b.important && !b.open) || about(b));
}

/** "I know this" on one bubble: its concept goes quiet everywhere. */
export function afterKnown(bubbles: Bubble[], id: string): Bubble[] {
  const concept = bubbles.find((b) => b.id === id)?.concept.id;
  return bubbles
    .filter((b) => b.id !== id && (b.important || b.concept.id !== concept))
    .map((b) => (b.concept.id === concept ? { ...b, level: "text" } : b));
}

/** Drops bubbles of closed sessions, and unread "waiting" ones of sessions that moved on. */
export function withoutStale(
  bubbles: Bubble[],
  sessions: Pick<SessionInfo, "id" | "status">[],
): Bubble[] {
  return bubbles.filter((b) => {
    if (!b.anchor?.startsWith("session.")) return true;
    const s = sessions.find((s) => `session.${s.id}` === b.anchor);
    if (!s) return false;
    return b.open || b.event !== "agent.waiting" || s.status === "waiting";
  });
}
