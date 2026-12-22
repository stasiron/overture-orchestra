// Mirror of src-tauri/src/codemap/mod.rs.
export interface MapStatus {
  exists: boolean;
  analyzedAt: string | null;
  commit: string | null;
  /** null = unknown. */
  commitsBehind: number | null;
}

export interface MapViewer {
  /** PowerShell line that serves the graph until its terminal is closed. */
  command: string;
  url: string;
}
