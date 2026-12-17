/** The parts of a keyboard event the terminal's clipboard keys depend on. */
export interface KeyInfo {
  type: string;
  key: string;
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  metaKey: boolean;
}

export type KeyAction = "paste" | "copy" | "pass";

/** Clipboard keys as in Windows Terminal: Ctrl+V (or Ctrl+Shift+V) pastes, Ctrl+C copies a
 *  selection (without one it stays the interrupt), Ctrl+Shift+C copies. Everything else goes to the program. */
export function keyAction(e: KeyInfo, hasSelection: boolean): KeyAction {
  if (e.type !== "keydown" || !e.ctrlKey || e.altKey || e.metaKey)
    return "pass";
  const k = e.key.toLowerCase();
  if (k === "v") return "paste";
  if (k === "c" && (e.shiftKey || hasSelection)) return "copy";
  return "pass";
}

/** Ctrl+V, which agents read as "paste the clipboard image", when the clipboard holds no text. */
export const IMAGE_PASTE_KEY = "\x16";
