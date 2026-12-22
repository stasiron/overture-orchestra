import { describe, expect, it } from "vitest";
import { bufferText, type TextBuffer } from "./terminalText";

/** A fake buffer; a row starting with "+" continues the one before it. */
function buffer(...rows: string[]): TextBuffer {
  return {
    length: rows.length,
    getLine(i) {
      const row = rows[i];
      if (row === undefined) return undefined;
      const isWrapped = row.startsWith("+");
      const text = isWrapped ? row.slice(1) : row;
      return {
        isWrapped,
        translateToString: (trim) => (trim ? text.trimEnd() : text),
      };
    },
  };
}

describe("bufferText", () => {
  it("joins wrapped rows and keeps the spaces at the join", () => {
    expect(bufferText(buffer("one two ", "+three   ", "four  "))).toBe(
      "one two three\nfour",
    );
  });

  it("drops empty lines at the end only", () => {
    expect(bufferText(buffer("a", "", "b", "  ", ""))).toBe("a\n\nb");
    expect(bufferText(buffer("", "  "))).toBe("");
  });

  it("keeps the end of a long text", () => {
    expect(bufferText(buffer("abc", "def"), 5)).toBe("c\ndef");
    expect(bufferText(buffer("x😀y"), 2)).toBe("y");
  });
});
