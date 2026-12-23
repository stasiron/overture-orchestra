// Mirrors of src-tauri/src/monitor/mod.rs.

export interface OwnUsage {
  cpuPct: number | null;
  ramMb: number | null;
  gpuPct: number | null;
  vramMb: number | null;
}

export interface UsageSample {
  tsMs: number;
  cpuPct: number | null;
  ramUsedMb: number | null;
  ramTotalMb: number | null;
  gpuPct: number | null;
  vramUsedMb: number | null;
  vramTotalMb: number | null;
  own: OwnUsage;
}
