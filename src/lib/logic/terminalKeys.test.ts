import { describe, expect, it } from "vitest";
import { keyAction, type KeyInfo } from "./terminalKeys";

const key = (k: string, p: Partial<KeyInfo> = {}): KeyInfo => ({
  type: "keydown",
  key: k,
  ctrlKey: true,
  altKey: false,
  shiftKey: false,
  metaKey: false,
  ...p,
});

describe("terminal clipboard keys", () => {
  it("pastes with Ctrl+V and Ctrl+Shift+V", () => {
    expect(keyAction(key("v"), false)).toBe("paste");
    expect(keyAction(key("V", { shiftKey: true }), false)).toBe("paste");
  });

  it("copies a selection, otherwise Ctrl+C stays the interrupt", () => {
    expect(keyAction(key("c"), true)).toBe("copy");
    expect(keyAction(key("c"), false)).toBe("pass");
    expect(keyAction(key("C", { shiftKey: true }), false)).toBe("copy");
  });

  it("leaves other keys and key releases to the program", () => {
    expect(keyAction(key("v", { type: "keyup" }), false)).toBe("pass");
    expect(keyAction(key("v", { altKey: true }), false)).toBe("pass");
    expect(keyAction(key("v", { ctrlKey: false }), false)).toBe("pass");
    expect(keyAction(key("d"), true)).toBe("pass");
  });
});
