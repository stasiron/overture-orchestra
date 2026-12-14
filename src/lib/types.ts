// Mirrors of Rust types (serde camelCase). Keep in sync with src-tauri/src/config/model.rs.

export type Provider = "claude" | "antigravity" | "codex" | "custom";
export type Tier = "light" | "medium" | "heavy";

export interface Project {
  id: string;
  name: string;
  path: string;
  color: string;
  githubEnabled: boolean;
}

export interface AgentProfile {
  id: string;
  label: string;
  provider: Provider;
  command: string;
  args: string[];
  instructionsArgs: string[] | null;
  color: string;
  tier: Tier;
}

export interface OrchestratorConfig {
  agentId: string;
  instructionsTemplate: string;
}

export interface ParallelLimits {
  claude: number;
  antigravity: number;
  codex: number;
  custom: number;
}

export interface UiConfig {
  closeToTray: boolean;
  terminalsDetached: boolean;
}

export interface AppConfig {
  version: number;
  projects: Project[];
  agents: AgentProfile[];
  orchestrator: OrchestratorConfig;
  taskPromptTemplate: string;
  parallelLimits: ParallelLimits;
  worktreeRoot: string | null;
  ui: UiConfig;
}

export interface ProjectCheck {
  exists: boolean;
  isGitRepo: boolean;
}
