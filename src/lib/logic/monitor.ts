import type { UsageSample } from "$lib/types-monitor";

/** 5 minutes of samples taken every 2 seconds. */
export const MAX_SAMPLES = 150;
export const SAMPLE_MS = 2000;
export const WINDOW_MS = MAX_SAMPLES * SAMPLE_MS;
/** A longer pause between two samples is drawn as a break in the line. */
const GAP_MS = SAMPLE_MS * 3;
export const OWN_LABEL = "2O, its agents and Ollama";

export interface Metric {
  label: "GPU" | "VRAM" | "CPU" | "RAM";
  unit: "pct" | "mb";
  total: (s: UsageSample) => number | null;
  own: (s: UsageSample) => number | null;
  max: (s: UsageSample) => number | null;
}

const full = () => 100;
export const METRICS: Metric[] = [
  {
    label: "GPU",
    unit: "pct",
    total: (s) => s.gpuPct,
    own: (s) => s.own.gpuPct,
    max: full,
  },
  {
    label: "VRAM",
    unit: "mb",
    total: (s) => s.vramUsedMb,
    own: (s) => s.own.vramMb,
    max: (s) => s.vramTotalMb,
  },
  {
    label: "CPU",
    unit: "pct",
    total: (s) => s.cpuPct,
    own: (s) => s.own.cpuPct,
    max: full,
  },
  {
    label: "RAM",
    unit: "mb",
    total: (s) => s.ramUsedMb,
    own: (s) => s.own.ramMb,
    max: (s) => s.ramTotalMb,
  },
];

export function addSample(
  list: UsageSample[],
  sample: UsageSample,
): UsageSample[] {
  return [...list, sample].slice(-MAX_SAMPLES);
}

export function formatValue(
  value: number | null,
  unit: Metric["unit"],
): string {
  if (value === null) return "–";
  return unit === "pct"
    ? `${Math.round(value)}%`
    : `${(value / 1024).toFixed(1)} GB`;
}

/** Current numbers of one metric as short texts and a full sentence. */
export function reading(m: Metric, s: UsageSample | undefined) {
  const total = formatValue(s ? m.total(s) : null, m.unit);
  const own = formatValue(s ? m.own(s) : null, m.unit);
  const max = s ? m.max(s) : null;
  const of =
    m.unit === "mb" && max !== null ? ` of ${formatValue(max, "mb")}` : "";
  return {
    total,
    own,
    tip: `${m.label}: ${total}${of} in total, ${own} by ${OWN_LABEL}`,
  };
}

/** Bar widths in percent; the 2O part never exceeds the total. */
export function barShares(m: Metric, s: UsageSample | undefined) {
  const max = s ? m.max(s) : null;
  const total = s ? m.total(s) : null;
  if (!s || !max || total === null) return { own: 0, rest: 0 };
  const used = Math.min(Math.max(total, 0), max);
  const own = Math.min(Math.max(m.own(s) ?? 0, 0), used);
  return { own: (own / max) * 100, rest: ((used - own) / max) * 100 };
}

/** SVG path over the last 5 minutes; missing values and pauses break the line. */
export function linePath(
  samples: UsageSample[],
  value: Metric["total"],
  max: Metric["max"],
  width: number,
  height: number,
): string {
  const end = samples.at(-1)?.tsMs ?? 0;
  let path = "";
  let prev: number | null = null;
  for (const s of samples) {
    const v = value(s);
    const top = max(s);
    if (v === null || !top || s.tsMs < end - WINDOW_MS) {
      prev = null;
      continue;
    }
    const x = (1 - (end - s.tsMs) / WINDOW_MS) * width;
    const y = height - (Math.min(Math.max(v, 0), top) / top) * height;
    const point = `${x.toFixed(1)} ${y.toFixed(1)}`;
    // "h0" makes a lone point visible as a dot (round line cap).
    path +=
      prev === null || s.tsMs - prev > GAP_MS ? `M${point}h0` : `L${point}`;
    prev = s.tsMs;
  }
  return path;
}
