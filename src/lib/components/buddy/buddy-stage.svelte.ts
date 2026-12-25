// What the robot sees of the window. Nothing runs while the window is hidden.
import { clip, type Box, type Size } from "$lib/logic/buddyPosition";

const LOOK_AGAIN_MS = 150;

/** What is left of it after the window and the scrolling panels around it. */
function shownBox(el: Element, win: Size): Box | null {
  let box = clip(el.getBoundingClientRect(), { left: 0, top: 0, ...win });
  for (let up = el.parentElement; box && up; up = up.parentElement) {
    if (getComputedStyle(up).overflow !== "visible")
      box = clip(box, up.getBoundingClientRect());
  }
  return box;
}

export function anchorBox(anchor: string | null, win: Size): Box | null {
  if (!anchor) return null;
  const el = document.querySelector(`[data-learn="${CSS.escape(anchor)}"]`);
  return el && shownBox(el, win);
}

function shownBoxes(elements: Iterable<Element>, win: Size): Box[] {
  return [...elements]
    .map((el) => shownBox(el, win))
    .filter((box) => box !== null);
}

/** The focused field (in a terminal it follows the cursor) and terminal cursors. */
export function cursorBoxes(win: Size): Box[] {
  const focused = document.activeElement?.matches(
    "input, textarea, select, [contenteditable]",
  )
    ? [document.activeElement]
    : [];
  const cursors = document.querySelectorAll(".xterm-cursor");
  return shownBoxes([...focused, ...cursors], win);
}

export function buttonBoxes(win: Size): Box[] {
  return shownBoxes(document.querySelectorAll("[data-learn-avoid]"), win);
}

export function dialogOpen(): boolean {
  return [...document.querySelectorAll('[aria-modal="true"]')].some(
    (el) => el.getClientRects().length > 0,
  );
}

export class Stage {
  visible = $state(true);
  /** Grows when things on screen may have moved. */
  moves = $state(0);
  modal = $state(false);
  reduced = $state(false);
  width = $state(0);
  height = $state(0);

  /** Returns the cleanup. */
  start(): () => void {
    let timer: ReturnType<typeof setTimeout> | undefined;
    const look = () => {
      timer = undefined;
      this.width = window.innerWidth;
      this.height = window.innerHeight;
      this.modal = dialogOpen();
      this.moves++;
    };
    const later = () => {
      if (this.visible) timer ??= setTimeout(look, LOOK_AGAIN_MS);
    };
    const observer = new MutationObserver(later);
    const show = () => {
      this.visible = document.visibilityState === "visible";
      observer.disconnect();
      clearTimeout(timer);
      timer = undefined;
      if (!this.visible) return;
      observer.observe(document.body, {
        subtree: true,
        childList: true,
        attributeFilter: ["class", "style", "hidden", "aria-modal"],
      });
      look();
    };
    const motion = window.matchMedia("(prefers-reduced-motion: reduce)");
    const still = () => (this.reduced = motion.matches);
    still();
    show();
    motion.addEventListener("change", still);
    document.addEventListener("visibilitychange", show);
    window.addEventListener("resize", later);
    window.addEventListener("scroll", later, true);
    window.addEventListener("focusin", later);
    return () => {
      observer.disconnect();
      clearTimeout(timer);
      motion.removeEventListener("change", still);
      document.removeEventListener("visibilitychange", show);
      window.removeEventListener("resize", later);
      window.removeEventListener("scroll", later, true);
      window.removeEventListener("focusin", later);
    };
  }
}
