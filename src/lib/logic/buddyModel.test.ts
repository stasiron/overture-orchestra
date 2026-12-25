import { describe, expect, it } from "vitest";
import raw from "../../../src-tauri/resources/local-models.json";
import type { LocalModels } from "$lib/types";
import {
  NO_GPU_MESSAGE,
  TOO_WEAK_GPU_MESSAGE,
  automaticLabel,
  buddyGpuAdvice,
  buddySetupNotice,
  localOnlyModels,
  selectedModelMissing,
} from "./buddyModel";
import type { LocalModel } from "./localModels";

const catalog = raw as LocalModel[];

const models = (patch: Partial<LocalModels> = {}): LocalModels => ({
  catalog,
  ollamaVersion: "0.6.0",
  downloaded: ["gemma3:4b"],
  models: [],
  ...patch,
});

describe("localOnlyModels", () => {
  it("drops Ollama cloud models in any letter case", () => {
    expect(
      localOnlyModels([
        "gemma3:4b",
        "gpt-oss:20b-cloud",
        "qwen3:cloud",
        "llama3.2:3b-CLOUD",
      ]),
    ).toEqual(["gemma3:4b"]);
  });
});

describe("automaticLabel and selection helpers", () => {
  it("shows the fallback summary model when it is local", () => {
    expect(automaticLabel("")).toBe("Automatic");
    expect(automaticLabel("gemma3:4b")).toBe("Automatic (gemma3:4b)");
    expect(automaticLabel("foo:cloud")).toBe("Automatic");
  });
  it("detects a missing chosen local model", () => {
    expect(selectedModelMissing("", ["gemma3:4b"])).toBe(false);
    expect(selectedModelMissing("gemma3:4b", ["gemma3:4b"])).toBe(false);
    expect(selectedModelMissing("llama3.2", ["llama3.2:latest"])).toBe(false);
    expect(selectedModelMissing("qwen2.5:7b", ["gemma3:4b"])).toBe(true);
    expect(selectedModelMissing("foo:cloud", ["gemma3:4b"])).toBe(false);
  });
});

describe("buddyGpuAdvice", () => {
  it("reports no GPU when there is no VRAM", () => {
    expect(buddyGpuAdvice([], catalog, [])).toEqual({
      status: "no-gpu",
      vramGb: 0,
      recommended: null,
      fit: null,
      downloaded: false,
      message: NO_GPU_MESSAGE,
    });
    expect(buddyGpuAdvice([{ vramMb: null }], catalog, []).status).toBe(
      "no-gpu",
    );
  });
  it("reports too-weak GPU when no summary model fits", () => {
    const advice = buddyGpuAdvice([{ vramMb: 2048 }], catalog, []);
    expect(advice.status).toBe("too-weak");
    expect(advice.recommended).toBeNull();
    expect(advice.message).toBe(TOO_WEAK_GPU_MESSAGE);
  });
  it("recommends the small summary model for a 4 GB GPU", () => {
    const advice = buddyGpuAdvice([{ vramMb: 4096 }], catalog, ["llama3.2:3b"]);
    expect(advice.status).toBe("ready");
    expect(advice.recommended?.name).toBe("llama3.2:3b");
    expect(advice.fit).toBe("fits");
    expect(advice.downloaded).toBe(true);
    expect(advice.message).toContain("4 GB VRAM: llama3.2:3b");
  });
  it("marks a tight recommendation when VRAM is just enough", () => {
    const advice = buddyGpuAdvice([{ vramMb: 3072 }], catalog, []);
    expect(advice.status).toBe("ready");
    expect(advice.recommended?.name).toBe("llama3.2:3b");
    expect(advice.fit).toBe("tight");
    expect(advice.downloaded).toBe(false);
  });
});

describe("buddySetupNotice", () => {
  const on = { enabled: true, summaryModel: "gemma3:4b" };

  it("returns null while loading or when ready", () => {
    expect(buddySetupNotice(null, "", on)).toBeNull();
    expect(buddySetupNotice(models(), "", on)).toBeNull();
    expect(
      buddySetupNotice(models(), "gemma3:4b", {
        enabled: true,
        summaryModel: "",
      }),
    ).toBeNull();
  });
  it("reports missing Ollama, missing local models, cloud models and off switch", () => {
    expect(
      buddySetupNotice(models({ ollamaVersion: null, downloaded: [] }), "", on)
        ?.kind,
    ).toBe("missing-ollama");
    expect(
      buddySetupNotice(models({ downloaded: ["foo:cloud"] }), "", on)?.kind,
    ).toBe("no-model");
    expect(buddySetupNotice(models(), "foo:cloud", on)?.kind).toBe("cloud");
    expect(
      buddySetupNotice(models(), "", { enabled: true, summaryModel: "x:cloud" })
        ?.kind,
    ).toBe("cloud");
    expect(
      buddySetupNotice(models(), "gemma3:4b", {
        enabled: false,
        summaryModel: "",
      })?.kind,
    ).toBe("local-off");
    expect(
      buddySetupNotice(models(), "", { enabled: true, summaryModel: "" })?.kind,
    ).toBe("no-summary");
  });
});
