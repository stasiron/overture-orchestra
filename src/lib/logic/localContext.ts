import { fit, fitLabel } from "./localModels";

export const CONTEXT_MIN = 16384;
export const CONTEXT_STEP = 8192;
const CONTEXT_CAP = 262144;
/** Ollama advises at least this much for coding agents. */
const AGENT_CONTEXT = 65536;

export function contextSliderMax(contextMax: number | null): number {
  return Math.max(
    CONTEXT_MIN,
    Math.min(contextMax ?? CONTEXT_CAP, CONTEXT_CAP),
  );
}

export interface ContextCaption {
  text: string;
  warnings: string[];
}

/** What a context of `context` tokens costs, compared with a card of `vramGb` (0 = none). */
export function contextCaption(
  model: { weightsMb: number; kvBytesPerToken: number | null },
  context: number,
  vramGb: number,
): ContextCaption {
  const parts = [`${context / 1024}K tokens`];
  const warnings: string[] = [];
  if (model.kvBytesPerToken !== null) {
    const needGb =
      (model.weightsMb + (context * model.kvBytesPerToken) / 1024 ** 2) / 1024;
    const status = fit({ minVramGb: needGb }, vramGb);
    const gb = (n: number) => Math.round(n * 10) / 10;
    parts.push(
      vramGb > 0
        ? `about ${gb(needGb)} of ${gb(vramGb)} GB`
        : `about ${gb(needGb)} GB`,
      fitLabel(status),
    );
    if (status === "too-big") {
      warnings.push("Part of the model will go to RAM and will be slow.");
    }
  }
  if (context < AGENT_CONTEXT) {
    warnings.push("Ollama recommends at least 64K for coding agents.");
  }
  return { text: parts.join(" · "), warnings };
}

// Letters, digits, . _ - / and at most one colon; a leading "-" would read as an option.
const MODEL_NAME = /^[A-Za-z0-9][A-Za-z0-9._/-]*(:[A-Za-z0-9._/-]+)?$/;

export function isSafeModelName(name: string): boolean {
  return MODEL_NAME.test(name);
}

export function checkModelName(name: string): void {
  if (!isSafeModelName(name)) throw new Error(`Unsafe model name: ${name}`);
}

/** PowerShell 5.1: writes a Modelfile to %TEMP% and creates 2O's copy of the model. */
export function createVariantCommand(
  command: string,
  model: string,
  variant: string,
  context: number,
): string {
  for (const name of [model, variant]) checkModelName(name);
  if (!Number.isSafeInteger(context) || context <= 0) {
    throw new Error(`Invalid context: ${context}`);
  }
  const file = `2o-Modelfile-${variant.replace(/[^A-Za-z0-9._-]/g, "-")}`;
  return [
    `$f = Join-Path $env:TEMP '${file}'`,
    `Set-Content -LiteralPath $f -Encoding ascii -Value 'FROM ${model}','PARAMETER num_ctx ${context}'`,
    `if ($?) { ${command.trim() || "ollama"} create ${variant} -f $f }`,
  ].join("; ");
}
