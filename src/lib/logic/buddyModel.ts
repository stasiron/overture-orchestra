import type { LocalModelConfig, LocalModels } from "$lib/types";
import {
  bestVramGb,
  fit,
  fitLabel,
  formatGb,
  isDownloaded,
  recommend,
  type LocalModel,
  type ModelFit,
} from "./localModels";
import { isCloudModel } from "./localTiles";

export const NO_GPU_MESSAGE = "No GPU detected: Bit uses built-in texts.";
export const TOO_WEAK_GPU_MESSAGE =
  "This GPU is too small for a local model: Bit uses built-in texts.";

export interface BuddyGpuAdvice {
  status: "no-gpu" | "too-weak" | "ready";
  vramGb: number;
  recommended: LocalModel | null;
  fit: ModelFit | null;
  downloaded: boolean;
  message: string;
}

export interface BuddySetupNotice {
  kind: "missing-ollama" | "no-model" | "cloud" | "local-off" | "no-summary";
  text: string;
}

/** Downloaded models that run locally (without Ollama cloud tags). */
export function localOnlyModels(downloaded: string[]): string[] {
  return downloaded.filter((name) => !isCloudModel(name));
}

/** Label for the Automatic option (mirrors summary/buddy.rs fallback). */
export function automaticLabel(summaryModel: string): string {
  const name = summaryModel.trim();
  return name && !isCloudModel(name) ? `Automatic (${name})` : "Automatic";
}

/** True when a chosen local model is no longer in Ollama's downloaded list. */
export function selectedModelMissing(
  selected: string,
  downloaded: string[],
): boolean {
  const name = selected.trim();
  return name !== "" && !isCloudModel(name) && !isDownloaded(name, downloaded);
}

/** Picks the best summary model for the detected GPU using `localModels.ts`. */
export function buddyGpuAdvice(
  gpus: { vramMb: number | null }[],
  catalog: LocalModel[],
  downloaded: string[],
): BuddyGpuAdvice {
  const vramGb = bestVramGb(gpus);
  if (vramGb <= 0) {
    return {
      status: "no-gpu",
      vramGb: 0,
      recommended: null,
      fit: null,
      downloaded: false,
      message: NO_GPU_MESSAGE,
    };
  }
  const recommended = recommend(catalog, vramGb).summary ?? null;
  if (!recommended) {
    return {
      status: "too-weak",
      vramGb,
      recommended: null,
      fit: null,
      downloaded: false,
      message: TOO_WEAK_GPU_MESSAGE,
    };
  }
  const modelFit = fit(recommended, vramGb);
  const have = isDownloaded(recommended.name, localOnlyModels(downloaded));
  const gpuText = formatGb(Math.round(vramGb * 1024));
  const state = have ? "downloaded" : "not downloaded";
  return {
    status: "ready",
    vramGb,
    recommended,
    fit: modelFit,
    downloaded: have,
    message: `Recommended for ${gpuText} VRAM: ${recommended.name} (${fitLabel(modelFit)}, ${state}).`,
  };
}

/** Explains why Bit cannot reach a local model yet, or null when ready. */
export function buddySetupNotice(
  models: LocalModels | null,
  learningModel: string,
  local: Pick<LocalModelConfig, "enabled" | "summaryModel">,
): BuddySetupNotice | null {
  if (!models) return null;
  if (!models.ollamaVersion) {
    return {
      kind: "missing-ollama",
      text: "Ollama is not installed. Set it up in Local model settings.",
    };
  }
  if (localOnlyModels(models.downloaded).length === 0) {
    return {
      kind: "no-model",
      text: "No local models are downloaded. Download one in Local model settings.",
    };
  }
  const chosen = learningModel.trim();
  const summary = local.summaryModel.trim();
  if (chosen && isCloudModel(chosen)) {
    return {
      kind: "cloud",
      text: `Model ${chosen} runs in the cloud. Bit uses only local models.`,
    };
  }
  if (!chosen && summary && isCloudModel(summary)) {
    return {
      kind: "cloud",
      text: `Summary model ${summary} runs in the cloud. Bit uses only local models.`,
    };
  }
  if (!local.enabled) {
    return {
      kind: "local-off",
      text: "Local model is turned off. Turn it on in Local model settings.",
    };
  }
  if (!chosen && !summary) {
    return {
      kind: "no-summary",
      text: "Automatic mode needs a summary model in Local model settings.",
    };
  }
  return null;
}
