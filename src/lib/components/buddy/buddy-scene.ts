// The scene on the screen as it is now; the rules are in `logic/buddyScene.ts`.
import type { Box, Size } from "$lib/logic/buddyPosition";
import { layout } from "$lib/logic/buddyScene";
import type { Held } from "$lib/logic/buddySpots";
import type { Bubble } from "$lib/logic/learnEngine";
import { configStore } from "$lib/stores/config.svelte";
import { anchorBox, buttonBoxes, cursorBoxes } from "./buddy-stage.svelte";

/** The anchor on screen; a tab of another project than the open one is not there. */
export function boxOf(bubble: Bubble, win: Size): Box | null {
  const { anchor, projectId } = bubble;
  if (anchor?.startsWith("tab.") && projectId !== configStore.selectedId)
    return null;
  return anchorBox(anchor, win);
}

const held: Held = new Map();

export function scene(
  bubbles: Bubble[],
  current: Bubble | undefined,
  typing: boolean,
  menu: boolean,
  strollX: number | null,
  win: Size,
) {
  const seen = {
    win,
    box: (bubble: Bubble) => boxOf(bubble, win),
    cursors: cursorBoxes(win),
    buttons: buttonBoxes(win),
    typing,
  };
  return layout(bubbles, current, seen, held, menu, strollX);
}
