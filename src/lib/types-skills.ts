import type { Provider } from "./types";

// Mirror of src-tauri/src/skills/overview.rs.
export interface SkillInfo {
  name: string;
  description: string;
  source: string | null;
  providers: Provider[];
  /** Installed by the skills CLI, so it can update and remove it. */
  managed: boolean;
  path: string;
}
