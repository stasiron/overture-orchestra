// Where the bubbles and the robot go on the screen as it is now.
import { place, type Size, type Spot } from "$lib/logic/buddyPosition";
import type { Bubble } from "$lib/logic/learnEngine";
import { anchorBox, avoidBoxes } from "./buddy-stage.svelte";

// Estimates, only for keeping clear of the cursor.
const KNOCK = { width: 280, height: 40 };
const OPEN = { width: 320, height: 260 };
const MENU = { width: 260, height: 150 };

export interface Stack {
  /** The anchor; "" = the corner, shared by all hidden anchors. */
  key: string;
  bubbles: Bubble[];
  spot: Spot;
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
    const key = anchorBox(bubble.anchor, win) ? bubble.anchor! : "";
    groups.set(key, [...(groups.get(key) ?? []), bubble]);
  }
  const stacks = [...groups].map(([key, list]) => {
    const size = list.some((b) => b.open)
      ? OPEN
      : { width: KNOCK.width, height: KNOCK.height * list.length };
    const spot = place(anchorBox(key, win), size, win, avoid);
    return { key, bubbles: list, spot };
  });
  const by = stacks.find((s) => s.bubbles.some((b) => b.id === current?.id));
  const size = menu ? MENU : { width: 0, height: 0 };
  return {
    stacks,
    robot: by?.spot ?? place(null, size, win, avoid, strollX),
  };
}
