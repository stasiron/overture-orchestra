// Mirrors of src-tauri/src/config (serde camelCase).
export interface UiConfig {
  closeToTray: boolean;
  restoreSessions: boolean;
  gitMiniView: "graph" | "tree";
  checksOrder: "newest" | "oldest";
  checksOpenOnly: boolean;
  gitLessons: boolean;
  /** Update programs and plugins once a day at start. */
  autoUpdate: boolean;
}

/** Mirrors src-tauri/src/config/local_model.rs. */
export interface LocalModelConfig {
  enabled: boolean;
  command: string;
  summaryModel: string;
  codeModel: string;
  language: string;
}
