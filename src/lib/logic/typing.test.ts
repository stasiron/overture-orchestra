import { describe, expect, it } from "vitest";
import { readyForText } from "./typing";

describe("readyForText", () => {
  it("waits while the agent asks to trust the folder", () => {
    expect(
      readyForText("Do you \x1b[1mtrust\x1b[0m the files in this folder?"),
    ).toBe(false);
    expect(readyForText("Do you trust the files in this folder?")).toBe(false);
    expect(readyForText("Welcome\n> ")).toBe(true);
    expect(readyForText("x".repeat(5000) + "> ")).toBe(true);
  });
});
