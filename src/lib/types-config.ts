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

// Mirrors of src-tauri/src/config/local_model.rs.
export type ModelRole = "summary" | "coding";

export interface LocalModelConfig {
  enabled: boolean;
  command: string;
  summaryModel: string;
  /** The person's own choices by model name; other models get the recommended role. */
  roles: Record<string, ModelRole>;
  /** Chosen context in tokens by model name. */
  contexts: Record<string, number>;
  language: string;
}
