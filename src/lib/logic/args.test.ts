import { describe, expect, it } from "vitest";
import { formatArgs, parseArgs } from "./args";

describe("parseArgs", () => {
  it("splits on any whitespace", () => {
    expect(parseArgs("  --model  sonnet\t{prompt} ")).toEqual([
      "--model",
      "sonnet",
      "{prompt}",
    ]);
  });
  it("groups quoted words and keeps empty quotes", () => {
    expect(parseArgs('-i "hello world" ""')).toEqual(["-i", "hello world", ""]);
    expect(parseArgs('--dir="C:/My Projects"')).toEqual([
      "--dir=C:/My Projects",
    ]);
  });
  it("returns nothing for blank input", () => {
    expect(parseArgs("   ")).toEqual([]);
  });
});

describe("formatArgs", () => {
  it("quotes only when needed", () => {
    expect(formatArgs(["--effort", "high", "a b", ""])).toBe(
      '--effort high "a b" ""',
    );
  });
  it("round-trips through parseArgs", () => {
    const cases = [
      ["--model", "opus", "{prompt}"],
      ["--add-dir", "C:/Users/me/My Projects", "-i", "{prompt}"],
      ["zażółć gęślą", "x"],
      [],
    ];
    for (const args of cases) expect(parseArgs(formatArgs(args))).toEqual(args);
  });
});
