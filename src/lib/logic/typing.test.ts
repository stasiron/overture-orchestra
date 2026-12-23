import { describe, expect, it } from "vitest";
import { readyForText, untilPrompt } from "./typing";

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

describe("untilPrompt", () => {
  const shell = (...outputs: (string | null)[]) => {
    let reads = 0;
    const output = async () => outputs[Math.min(reads++, outputs.length - 1)];
    return { ready: untilPrompt(output, async () => {}), reads: () => reads };
  };

  it("is ready as soon as the prompt shows", async () => {
    const s = shell("", "Loading profile", "PS C:\\work> ");
    expect(await s.ready).toBe(true);
    expect(s.reads()).toBe(3);
  });

  it("gives up on a closed terminal and on another prompt", async () => {
    expect(await shell("", null).ready).toBe(false);
    expect(await shell("my prompt $ ").ready).toBe(false);
  });
});
