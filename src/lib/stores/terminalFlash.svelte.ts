/** The terminal "Show terminal" points at: scrolled to, focused and framed for 2 s. */
class TerminalFlash {
  id = $state<string | null>(null);
  /** Grows on every call, so the same terminal can be shown again. */
  seq = $state(0);
  private timer: ReturnType<typeof setTimeout> | undefined;

  show(id: string) {
    clearTimeout(this.timer);
    this.id = id;
    this.seq++;
    this.timer = setTimeout(() => (this.id = null), 2000);
  }
}

export const terminalFlash = new TerminalFlash();

/** `{@attach}` for the element around a terminal; the frame is styled in `app.css`. */
export const flashFrame = (sessionId: string) => (node: HTMLElement) => {
  if (terminalFlash.id !== sessionId) return;
  void terminalFlash.seq;
  node.dataset.flash = "";
  // Two frames: a view that was just opened has to size its grid first.
  let frame = requestAnimationFrame(() => {
    frame = requestAnimationFrame(() => {
      node.scrollIntoView({ block: "nearest" });
      node.querySelector<HTMLElement>(".xterm-helper-textarea")?.focus();
    });
  });
  return () => {
    cancelAnimationFrame(frame);
    delete node.dataset.flash;
  };
};
