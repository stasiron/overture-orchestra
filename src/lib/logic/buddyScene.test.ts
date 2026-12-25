import { describe, expect, it } from "vitest";
import { ROBOT, type Box } from "./buddyPosition";
import { layout, type Seen } from "./buddyScene";
import type { Held } from "./buddySpots";
import type { Bubble } from "./learnEngine";

const win = { width: 1200, height: 800 };
// Two terminals side by side and a tab.
const boxes: Record<string, Box> = {
  "session.a": { left: 0, top: 40, width: 600, height: 700 },
  "session.b": { left: 608, top: 40, width: 500, height: 700 },
  "tab.git": { left: 300, top: 10, width: 60, height: 30 },
};
const bubble = (id: string, anchor: string, open = false) =>
  ({ id, anchor, open, important: false }) as Bubble;
const a = bubble("1", "session.a");
const b = bubble("2", "session.b");
const git = bubble("3", "tab.git");

const see = (p: Partial<Seen> = {}): Seen => ({
  win,
  box: (x) => boxes[x.anchor!] ?? null,
  cursors: [],
  buttons: [],
  typing: false,
  ...p,
});
const cursor = { left: 400, top: 660, width: 8, height: 16 };
const run = (
  list: Bubble[],
  current = list[0],
  seen = see(),
  held: Held = new Map(),
) => layout(list, current, seen, held, false, null);
const folded = (scene: ReturnType<typeof run>) =>
  Object.fromEntries(
    scene.stacks.flatMap((s) => s.items.map((i) => [i.bubble.id, i.folded])),
  );

describe("buddyScene", () => {
  it("shows text only where the robot stands; the rest are icons", () => {
    const scene = run([a, b, git]);
    expect(folded(scene)).toEqual({ 1: false, 2: true, 3: true });
    const stack = scene.stacks.find((s) => s.key === "session.a")!;
    expect(scene.robot).toEqual(stack.spot);
  });

  it("keeps a terminal's matter in the corner of its own card", () => {
    const [stack] = run([b]).stacks;
    const spot = { x: 1108 - ROBOT - 8, y: 740 - ROBOT - 8 };
    expect(stack.spot).toMatchObject({ ...spot, up: true, end: true });
    expect(stack.max).toEqual({ width: 484, height: 638 });
    const bar = { left: 608, top: 690, width: 500, height: 50 };
    const [lifted] = run([b], b, see({ buttons: [bar] })).stacks;
    expect(lifted.spot).toMatchObject({ x: spot.x, y: 690 - ROBOT - 8 });
  });

  it("folds it in place while typing and off the cursor", () => {
    const at = run([a]).stacks[0].spot;
    const typing = run([a], a, see({ typing: true }));
    const covered = run([a], a, see({ cursors: [cursor] }));
    for (const scene of [typing, covered]) {
      expect(folded(scene)).toEqual({ 1: true });
      expect(scene.stacks[0].spot).toEqual(at);
      expect(scene.robot).toEqual(at);
    }
    // Asked for by a click, it opens over the cursor; typing still folds it.
    const read = { ...a, open: true };
    const open = see({ cursors: [cursor] });
    expect(folded(run([read], read, open))).toEqual({ 1: false });
    const busy = see({ typing: true });
    expect(folded(run([read], read, busy))).toEqual({ 1: true });
  });

  it("leaves a hidden terminal's matter as an icon off the other cards", () => {
    const away = bubble("4", "session.gone");
    const scene = run([b, away], away);
    expect(folded(scene)).toEqual({ 2: true, 4: true });
    const [card, corner] = scene.stacks;
    expect(corner.key).toBe("");
    const apart =
      Math.abs(corner.spot.x - card.spot.x) >= ROBOT ||
      Math.abs(corner.spot.y - card.spot.y) >= ROBOT;
    expect(apart).toBe(true);
  });

  it("does not move an open bubble or a typed-around one", () => {
    const held: Held = new Map();
    const read = { ...git, open: true };
    const first = run([read], read, see(), held).robot;
    const under = { left: first.x, top: first.y, width: 8, height: 16 };
    const moved = see({ cursors: [under] });
    expect(run([read], read, moved, held).robot).toEqual(first);
    const typing = { ...moved, typing: true };
    const knock = run([git], git, see(), held).robot;
    expect(run([git], git, typing, held).robot).toEqual(knock);
  });

  it("stays where it is when what was in the way goes", () => {
    const held: Held = new Map();
    const corner = run([], undefined, see(), held).robot;
    const under = { left: corner.x, top: corner.y, width: 8, height: 16 };
    const typing = see({ cursors: [under], typing: true });
    expect(run([], undefined, typing, held).robot).toEqual(corner);
    const aside = run([], undefined, see({ cursors: [under] }), held).robot;
    expect(aside).not.toEqual(corner);
    expect(run([], undefined, see(), held).robot).toEqual(aside);
  });
});
