import { describe, expect, it } from "vitest";
import raw from "../../../src-tauri/resources/local-models.json";
import {
  INSTALL_OLLAMA_COMMAND,
  bestVramGb,
  fit,
  fitLabel,
  formatGb,
  isDownloaded,
  pullModelCommand,
  recommend,
  type LocalModel,
} from "./localModels";

const catalog = raw as LocalModel[];

const model = (
  name: string,
  tier: LocalModel["tier"],
  minVramGb: number,
  contextK = 128,
): LocalModel => ({
  name,
  tier,
  downloadGb: minVramGb - 1,
  minVramGb,
  contextK,
  note: "",
  source: "",
});

const pick = (vramGb: number) => {
  const r = recommend(catalog, vramGb);
  return [r.summary?.name, r.code?.name];
};

describe("fit", () => {
  const m = model("m", "summary", 8.5);
  it("fits when the model needs at most 85% of the VRAM", () => {
    expect(fit(m, 10)).toBe("fits");
    expect(fit(m, 12)).toBe("fits");
  });
  it("is tight between 85% and 100% of the VRAM", () => {
    expect(fit(m, 9.9)).toBe("tight");
    expect(fit(m, 8.5)).toBe("tight");
  });
  it("is too big above the VRAM", () => {
    expect(fit(m, 8)).toBe("too-big");
  });
});

describe("recommend with the bundled catalog", () => {
  it("8 GB: a small summary model, only a tight coding model", () => {
    expect(pick(8)).toEqual(["qwen2.5:7b", "qwen2.5-coder:7b"]);
    expect(fit(recommend(catalog, 8).code!, 8)).toBe("tight");
  });
  it("12 GB: the coder with a long context that fits", () => {
    expect(pick(12)).toEqual(["qwen2.5:7b", "ministral-3:8b"]);
  });
  it("16 GB: a long context goes before the larger 14b coder", () => {
    expect(pick(16)).toEqual(["qwen2.5:7b", "qwen3.5:9b"]);
  });
  it("24 GB: the largest coder that fits, not a tight one", () => {
    expect(pick(24)).toEqual(["qwen2.5:7b", "devstral:24b"]);
  });
  it("4 GB: a summary model but no coding model", () => {
    expect(pick(4)).toEqual(["llama3.2:3b", undefined]);
  });
});

describe("recommend", () => {
  it("returns nothing for an empty catalog", () => {
    expect(recommend([], 24)).toEqual({});
  });
  it("prefers a long context only for coding, and only among equal fits", () => {
    const tier = (t: LocalModel["tier"], long: number) =>
      recommend([model("long", t, long, 64), model("short", t, 10, 32)], 16);
    expect(tier("code", 8).code?.name).toBe("long");
    expect(tier("summary", 8).summary?.name).toBe("short");
    expect(tier("code", 15).code?.name).toBe("short");
  });
  it("never puts a summary model in the code tier", () => {
    const r = recommend([model("s", "summary", 4)], 24);
    expect(r.code).toBeUndefined();
    expect(r.summary?.name).toBe("s");
  });
});

describe("bundled catalog", () => {
  it("has 6 to 12 entries spanning about 4 to 24 GB of VRAM", () => {
    expect(catalog.length).toBeGreaterThanOrEqual(6);
    expect(catalog.length).toBeLessThanOrEqual(12);
    const need = catalog.map((m) => m.minVramGb);
    expect(Math.min(...need)).toBeLessThanOrEqual(4);
    expect(Math.max(...need)).toBeLessThanOrEqual(24);
  });
  it("names a tag, its library page and a margin above the download", () => {
    for (const m of catalog) {
      const [base, tag] = m.name.split(":");
      expect(tag).toBeTruthy();
      expect(m.source).toBe(`https://ollama.com/library/${base}`);
      expect(m.minVramGb).toBeGreaterThan(m.downloadGb);
      expect(m.contextK).toBeGreaterThanOrEqual(32);
      expect(m.note).not.toBe("");
      expect(["summary", "code"]).toContain(m.tier);
    }
  });
});

describe("hardware and ollama helpers", () => {
  it("picks the largest GPU VRAM in GiB", () => {
    expect(bestVramGb([])).toBe(0);
    expect(bestVramGb([{ vramMb: null }, { vramMb: 8192 }])).toBe(8);
    expect(bestVramGb([{ vramMb: 8192 }, { vramMb: 24576 }])).toBe(24);
  });
  it("formats MiB as GiB cleanly", () => {
    expect(formatGb(8192)).toBe("8 GB");
    expect(formatGb(15872)).toBe("15.5 GB");
  });
  it("matches downloaded names with or without :latest", () => {
    expect(isDownloaded("qwen2.5:7b", ["qwen2.5:7b"])).toBe(true);
    expect(isDownloaded("llama3.2", ["llama3.2:latest"])).toBe(true);
    expect(isDownloaded("qwen2.5:7b", ["gemma3:4b"])).toBe(false);
  });
  it("builds labels and terminal commands", () => {
    expect(fitLabel("fits")).toBe("Fits");
    expect(fitLabel("tight")).toBe("Tight");
    expect(fitLabel("too-big")).toBe("Too big");
    expect(INSTALL_OLLAMA_COMMAND).toBe("winget install --id Ollama.Ollama -e");
    expect(pullModelCommand("", "qwen2.5:7b")).toBe("ollama pull qwen2.5:7b");
  });
});
