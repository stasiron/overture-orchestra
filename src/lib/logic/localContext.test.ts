import { describe, expect, it } from "vitest";
import {
  contextCaption,
  contextSliderMax,
  createVariantCommand,
} from "./localContext";

const model = { weightsMb: 9 * 1024, kvBytesPerToken: 196608 };

describe("context slider", () => {
  it("limits the range", () => {
    expect(contextSliderMax(40960)).toBe(40960);
    expect(contextSliderMax(1_000_000)).toBe(262144);
    expect(contextSliderMax(8192)).toBe(16384);
    expect(contextSliderMax(null)).toBe(262144);
  });

  it("describes the memory and warns", () => {
    expect(contextCaption(model, 32768, 16)).toEqual({
      text: "32K tokens · about 15 of 16 GB · Tight",
      warnings: ["Ollama recommends at least 64K for coding agents."],
    });
    expect(contextCaption(model, 65536, 16).warnings).toEqual([
      "Part of the model will go to RAM and will be slow.",
    ]);
    expect(
      contextCaption({ ...model, kvBytesPerToken: null }, 65536, 16),
    ).toEqual({ text: "64K tokens", warnings: [] });
    expect(contextCaption(model, 65536, 0).text).toBe(
      "64K tokens · about 21 GB · Too big",
    );
  });
});

describe("createVariantCommand", () => {
  const make = (m: string, v = "x:7b-2o-32k", c = 32768) =>
    createVariantCommand("ollama", m, v, c);

  it("writes a Modelfile and creates the copy", () => {
    expect(
      createVariantCommand(
        " ",
        "qwen2.5-coder:14b",
        "qwen2.5-coder:14b-2o-32k",
        32768,
      ),
    ).toBe(
      "$f = Join-Path $env:TEMP '2o-Modelfile-qwen2.5-coder-14b-2o-32k'; " +
        "Set-Content -LiteralPath $f -Encoding ascii -Value 'FROM qwen2.5-coder:14b','PARAMETER num_ctx 32768'; " +
        "if ($?) { ollama create qwen2.5-coder:14b-2o-32k -f $f }",
    );
  });

  it("rejects injection instead of cleaning it", () => {
    for (const bad of [
      "",
      "a'b",
      'a"b',
      "a;calc",
      "a$(calc)",
      "a\ncalc",
      "a\n",
      "a b",
      "a`b",
      "a:b:c",
      "-f",
      "a’b",
    ]) {
      expect(() => make(bad)).toThrow();
      expect(() => make("x:7b", bad)).toThrow();
    }
    for (const c of [0, -1, 1.5, NaN, Infinity, "1; calc" as never]) {
      expect(() => make("x:7b", "x:7b-2o-32k", c)).toThrow();
    }
  });
});
