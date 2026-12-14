import { describe, expect, it } from "vitest";
import { isHexColor, luminance, readableTextColor } from "./color";

describe("isHexColor", () => {
  it("accepts #RRGGBB in any case", () => {
    expect(isHexColor("#E4572E")).toBe(true);
    expect(isHexColor("#abcdef")).toBe(true);
  });
  it("rejects other formats", () => {
    for (const s of ["E4572E", "#FFF", "#GGGGGG", "#1234567", ""]) {
      expect(isHexColor(s)).toBe(false);
    }
  });
});

describe("luminance", () => {
  it("is 0 for black and 1 for white", () => {
    expect(luminance("#000000")).toBe(0);
    expect(luminance("#ffffff")).toBeCloseTo(1);
  });
});

describe("readableTextColor", () => {
  it("uses black on light colors", () => {
    expect(readableTextColor("#ffffff")).toBe("#000000");
    expect(readableTextColor("#FFCA28")).toBe("#000000");
    expect(readableTextColor("#29B6F6")).toBe("#000000");
  });
  it("uses white on dark colors", () => {
    expect(readableTextColor("#000000")).toBe("#ffffff");
    expect(readableTextColor("#5C6BC0")).toBe("#ffffff");
    expect(readableTextColor("#B4532A")).toBe("#ffffff");
  });
  it("falls back to white for invalid input", () => {
    expect(readableTextColor("nope")).toBe("#ffffff");
  });
});
