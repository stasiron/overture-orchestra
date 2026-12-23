/** One entry of `src-tauri/resources/local-models.json`. */
export interface LocalModel {
  name: string;
  tier: "summary" | "code";
  downloadGb: number;
  minVramGb: number;
  /** Longest context in thousands of tokens. */
  contextK: number;
  note: string;
  source: string;
}

export type ModelFit = "fits" | "tight" | "too-big";

export interface Recommendation {
  summary?: LocalModel;
  code?: LocalModel;
}

export const NO_CODE_MODEL = "No local coding model fits this GPU";

/** Share of VRAM a model may need and still count as "fits". */
const FITS_SHARE = 0.85;

/** Ollama advises at least this many thousand tokens for coding agents. */
const AGENT_CONTEXT_K = 64;

/** fits: needs at most 85% of the VRAM; tight: at most 100%; otherwise too big. */
export function fit(
  model: Pick<LocalModel, "minVramGb">,
  vramGb: number,
): ModelFit {
  if (model.minVramGb <= vramGb * FITS_SHARE) return "fits";
  if (model.minVramGb <= vramGb) return "tight";
  return "too-big";
}

/** Largest model of the tier that fits; when none fits, the largest tight one.
 *  Coding models with a context long enough for an agent go before all others. */
function best(
  catalog: LocalModel[],
  tier: LocalModel["tier"],
  vramGb: number,
): LocalModel | undefined {
  const inTier = catalog.filter((m) => m.tier === tier);
  for (const wanted of ["fits", "tight"] as const) {
    const ok = inTier.filter((m) => fit(m, vramGb) === wanted);
    if (ok.length > 0) {
      const long = ok.filter((m) => m.contextK >= AGENT_CONTEXT_K);
      const from = tier === "code" && long.length > 0 ? long : ok;
      return from.reduce((a, b) => (b.minVramGb > a.minVramGb ? b : a));
    }
  }
  return undefined;
}

/** The recommended model per tier for a GPU with `vramGb` of memory. */
export function recommend(
  catalog: LocalModel[],
  vramGb: number,
): Recommendation {
  return {
    summary: best(catalog, "summary", vramGb),
    code: best(catalog, "code", vramGb),
  };
}

/** Largest detected GPU memory in GiB (0 when no GPU has reported VRAM). */
export function bestVramGb(gpus: { vramMb: number | null }[]): number {
  let maxMb = 0;
  for (const g of gpus) {
    if (g.vramMb && g.vramMb > maxMb) maxMb = g.vramMb;
  }
  return maxMb / 1024;
}

/** Formats MiB as GiB (e.g. 8192 -> "8 GB", 15872 -> "15.5 GB"). */
export function formatGb(mb: number): string {
  const gb = Math.round((mb / 1024) * 10) / 10;
  return `${Number.isInteger(gb) ? gb.toFixed(0) : gb.toFixed(1)} GB`;
}

function fullName(name: string): string {
  const trimmed = name.trim();
  const last = trimmed.split("/").pop() ?? trimmed;
  return last.includes(":") ? trimmed : `${trimmed}:latest`;
}

/** Matches `ollama list` names (missing tag defaults to `:latest`). */
export function isDownloaded(model: string, downloaded: string[]): boolean {
  const want = fullName(model);
  return downloaded.some((d) => fullName(d) === want);
}

export function fitLabel(value: ModelFit): string {
  if (value === "fits") return "Fits";
  if (value === "tight") return "Tight";
  return "Too big";
}

export const INSTALL_OLLAMA_COMMAND = "winget install --id Ollama.Ollama -e";

export function pullModelCommand(command: string, model: string): string {
  return `${command.trim() || "ollama"} pull ${model}`;
}
