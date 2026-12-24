// The robot's waiting and wandering. Call during component setup; no timers in a hidden window.
import { buddyStore } from "$lib/stores/buddy.svelte";
import { dialogOpen, type Stage } from "./buddy-stage.svelte";

const TYPING_MS = 3000;
const VISIT_MS = 8000;
const SLEEP_MS = 3 * 60_000;
const STROLL_MS = 20_000;

/** New bubbles wait while a dialog is open or the human is typing. */
export function heldBubbles(stage: Stage): (id: string) => boolean {
  let ids = $state.raw(new Set<string>());
  $effect(() => {
    const all = new Set(buddyStore.bubbles.map((b) => b.id));
    const wait = buddyStore.lastKeyMs + TYPING_MS - Date.now();
    if (!stage.visible || stage.modal) return;
    const show = () => {
      if (!dialogOpen()) ids = all;
    };
    if (wait <= 0) return show();
    const timer = setTimeout(show, wait);
    return () => clearTimeout(timer);
  });
  return (id) => ids.has(id);
}

/** Which of the knocking bubbles the robot stands by; a new first one resets it. */
export function visiting(
  stage: Stage,
  count: () => number,
  first: () => string | undefined,
): () => number {
  let turn = $state(0);
  $effect(() => {
    void first();
    turn = 0;
  });
  $effect(() => {
    if (!stage.visible || count() < 2) return;
    const timer = setInterval(() => turn++, VISIT_MS);
    return () => clearInterval(timer);
  });
  return () => turn;
}

/** With nothing to say: a walk along the bottom edge every 20-40 s, later sleep. */
export function idling(
  stage: Stage,
  busy: () => boolean,
  walks: () => boolean,
) {
  let asleep = $state(false);
  let strollX = $state<number | null>(null);
  $effect(() => {
    asleep = false;
    if (!stage.visible || busy()) return;
    const timer = setTimeout(() => (asleep = true), SLEEP_MS);
    return () => clearTimeout(timer);
  });
  $effect(() => {
    if (!stage.visible || busy() || asleep || !walks()) return;
    let timer: ReturnType<typeof setTimeout>;
    const next = () => {
      timer = setTimeout(
        () => {
          strollX = Math.random() * stage.width;
          next();
        },
        STROLL_MS * (1 + Math.random()),
      );
    };
    next();
    return () => clearTimeout(timer);
  });
  return {
    get asleep() {
      return asleep;
    },
    get strollX() {
      return walks() ? strollX : null;
    },
  };
}
