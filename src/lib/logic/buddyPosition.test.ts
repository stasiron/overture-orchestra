import { describe, expect, it } from "vitest";
import {
  clip,
  place,
  ROBOT,
  stackStyle,
  stacksTouch,
  type Box,
} from "./buddyPosition";

const win = { width: 1200, height: 800 };
const none = { width: 0, height: 0 };
const tab: Box = { left: 300, top: 10, width: 60, height: 30 };
const card: Box = { left: 30, top: 40, width: 1165, height: 755 };
const inWindow = (s: { x: number; y: number }) =>
  s.x >= 0 && s.y >= 0 && s.x + ROBOT <= win.width && s.y + ROBOT <= win.height;

describe("buddyPosition", () => {
  it("keeps only the part of an element that is on screen", () => {
    const screen = { left: 0, top: 0, ...win };
    expect(clip({ left: 0, top: 0, width: 0, height: 0 }, screen)).toBeNull();
    expect(clip({ ...tab, top: -40 }, screen)).toBeNull();
    expect(clip(tab, screen)).toEqual(tab);
    // A tab half scrolled out of the tab bar, and one scrolled out of it.
    const bar = { left: 330, top: 0, width: 200, height: 50 };
    expect(clip(tab, bar)).toEqual({ ...tab, left: 330, width: 30 });
    expect(clip({ ...tab, left: 200 }, bar)).toBeNull();
  });

  it("stands above the buttons of an ended terminal", () => {
    const bar = { left: 30, top: 745, width: 1165, height: 50 };
    const spot = place(card, { width: 280, height: 40 }, win, [bar]);
    expect(spot).toMatchObject({ x: 1139, y: 683, up: true });
  });

  it("opens to the side with more room", () => {
    const stack = { width: 320, height: 360 };
    const upper = { left: 270, top: 60, width: 900, height: 285 };
    expect(place(upper, stack, win, [])).toMatchObject({ y: 289, up: false });
  });

  it("stands in the bottom right corner without an anchor", () => {
    const spot = place(null, none, win, []);
    expect(spot).toEqual({ x: 1144, y: 744, up: true, end: true });
  });

  it("stands just below a small anchor", () => {
    const spot = place(tab, none, win, []);
    expect(spot).toMatchObject({ x: 300, y: 46, up: false, end: false });
  });

  it("stands inside a panel, never on its neighbour", () => {
    const spot = place(card, none, win, []);
    expect(spot).toMatchObject({ x: 1139, y: 739 });
    expect(inWindow(spot)).toBe(true);
    // Room below it for the robot, but that is the next terminal.
    const upper = { left: 270, top: 60, width: 900, height: 300 };
    // Its bubbles open inwards, not down over the next terminal's buttons.
    const spot2 = place(upper, { width: 280, height: 40 }, win, []);
    expect(spot2).toMatchObject({ x: 1114, y: 304, up: true });
  });

  it("keeps the robot and its bubbles off the cursor", () => {
    const cursor = { left: 1150, top: 750, width: 8, height: 16 };
    const moved = place(card, none, win, [cursor]);
    expect(moved.y).toBeLessThan(cursor.top - ROBOT);
    // Free for the robot, but the bubbles above it would cover the cursor.
    const above = { left: 1000, top: 600, width: 8, height: 16 };
    const stack = { width: 320, height: 240 };
    expect(place(null, none, win, [above])).toMatchObject({ x: 1144, y: 744 });
    expect(place(null, stack, win, [above])).toMatchObject({ x: 8, y: 744 });
  });

  it("strolls along the bottom edge and stays in the window", () => {
    expect(place(null, none, win, [], 500)).toMatchObject({ x: 500, y: 744 });
    expect(inWindow(place(null, none, win, [], 5000))).toBe(true);
  });

  it("finds bubbles that would cover each other", () => {
    const size = { width: 280, height: 40 };
    const at = (left: number) => ({
      spot: place({ ...tab, left }, size, win, []),
      size,
    });
    expect(stacksTouch(at(300), at(370))).toBe(true);
    expect(stacksTouch(at(100), at(500))).toBe(false);
  });

  it("anchors the bubbles by the edge next to the robot", () => {
    const corner = place(null, none, win, []);
    expect(stackStyle(corner, win)).toBe("right: 8px; bottom: 62px");
    const below = place(tab, none, win, []);
    expect(stackStyle(below, win)).toBe("left: 300px; top: 100px");
  });
});
