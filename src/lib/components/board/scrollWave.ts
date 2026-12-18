import { scrollLeftFor } from "$lib/logic/boardScroll";

/** Smoothly scrolls the board container so that wave `active` is in view. */
export function scrollToWave(tree: HTMLElement, active: number) {
  const cols = [...tree.querySelectorAll<HTMLElement>(".layer")];
  if (cols.length === 0) return;
  const left = scrollLeftFor(
    cols.map((c) => c.offsetLeft),
    cols[0].offsetWidth,
    active,
  );
  tree.scrollTo({ left, behavior: "smooth" });
}
