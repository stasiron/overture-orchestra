// Where the bubbles and the robot go on the screen as it is now.
import {
  place,
  stacksTouch,
  type Box,
  type Size,
  type Spot,
} from "$lib/logic/buddyPosition";
import type { Bubble } from "$lib/logic/learnEngine";
import { buddyStore } from "$lib/stores/buddy.svelte";
import { configStore } from "$lib/stores/config.svelte";
import { anchorBox, avoidBoxes } from "./buddy-stage.svelte";

// Estimates for a knocking bubble and the menu.
const KNOCK = { width: 280, height: 40 };
/** The limits from BuddyBubble.svelte. */
const OPEN = { width: 320, heightPart: 0.45 };
const MENU = { width: 260, height: 150 };

export interface Stack {
  /** The anchor; "" = the corner, shared by all hidden anchors. */
  key: string;
  bubbles: Bubble[];
  spot: Spot;
  size: Size;
}

/** The anchor on screen; a tab of another project than the open one is not there. */
export function boxOf(bubble: Bubble, win: Size): Box | null {
  const { anchor, projectId } = bubble;
  if (anchor?.startsWith("tab.") && projectId !== configStore.selectedId)
    return null;
  return anchorBox(anchor, win);
}

let held: { at: string; spot: Spot } | null = null;

/** An open bubble stays put while programs print; typing may move it off the cursor. */
const openSize = (win: Size): Size => ({
  width: OPEN.width,
  height: OPEN.heightPart * win.height,
});

function placeOpen(id: string, box: Box | null, win: Size, avoid: Box[]) {
  const at = JSON.stringify([id, box, win, buddyStore.lastKeyMs]);
  if (held?.at !== at) {
    held = { at, spot: place(box, openSize(win), win, avoid) };
  }
  return held.spot;
}

export function scene(
  bubbles: Bubble[],
  current: Bubble | undefined,
  menu: boolean,
  strollX: number | null,
  win: Size,
): { stacks: Stack[]; robot: Spot } {
  const avoid = avoidBoxes(win);
  const groups = new Map<string, Bubble[]>();
  for (const bubble of bubbles) {
    const key = boxOf(bubble, win) ? bubble.anchor! : "";
    groups.set(key, [...(groups.get(key) ?? []), bubble]);
  }
  const stacks: Stack[] = [];
  for (const [key, list] of groups) {
    const open = list.find((b) => b.open);
    const size = open
      ? openSize(win)
      : { width: KNOCK.width, height: KNOCK.height * list.length };
    const box = anchorBox(key, win);
    const spot = open
      ? placeOpen(open.id, box, win, avoid)
      : place(box, size, win, avoid);
    // Neighbours, e.g. two tabs, share one stack, or one would cover the other.
    const near = stacks.find((s) => stacksTouch(s, { spot, size }));
    if (near) near.bubbles.push(...list);
    else stacks.push({ key, bubbles: list, spot, size });
  }
  const by = stacks.find((s) => s.bubbles.some((b) => b.id === current?.id));
  const size = menu ? MENU : { width: 0, height: 0 };
  return {
    stacks,
    robot: by?.spot ?? place(null, size, win, avoid, strollX),
  };
}
