/** One entry of `src-tauri/resources/local-models.json`. */
export interface LocalModel {
  name: string;
  tier: "summary" | "code";
  downloadGb: number;
  minVramGb: number;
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

/** fits: needs at most 85% of the VRAM; tight: at most 100%; otherwise too big. */
export function fit(model: LocalModel, vramGb: number): ModelFit {
  if (model.minVramGb <= vramGb * FITS_SHARE) return "fits";
  if (model.minVramGb <= vramGb) return "tight";
  return "too-big";
}

/** Largest model of the tier that fits; when none fits, the largest tight one. */
function best(
  catalog: LocalModel[],
  tier: LocalModel["tier"],
  vramGb: number,
): LocalModel | undefined {
  const inTier = catalog.filter((m) => m.tier === tier);
  for (const wanted of ["fits", "tight"] as const) {
    const ok = inTier.filter((m) => fit(m, vramGb) === wanted);
    if (ok.length > 0) {
      return ok.reduce((a, b) => (b.minVramGb > a.minVramGb ? b : a));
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
