// Mirrors of Rust types (serde camelCase). Keep in sync with src-tauri/src/config/model.rs.
import type { LearningConfig } from "./types-learning";
import type { LocalModelConfig, UiConfig } from "./types-config";
import type { ReviewLevel, SkillChoice, SkillRule } from "./types-skills";

export type Provider = "claude" | "antigravity" | "codex" | "custom";

export interface Project {
  id: string;
  name: string;
  path: string;
  color: string;
  githubEnabled: boolean;
  /** null = not asked yet. */
  trustAgyWorktrees: boolean | null;
  /** Only hides agent elements in the UI. */
  hideAi: boolean;
  autoFetch: boolean;
  /** Educational mode in this project. */
  learning: boolean;
}

export interface AgentProfile {
  id: string;
  label: string;
  provider: Provider;
  command: string;
  args: string[];
  instructionsArgs: string[] | null;
  color: string;
  /** Fills "{model}" in args. */
  model: string | null;
  /** Reasoning levels; fill "{effort}". */
  efforts: string[];
  defaultEffort: string | null;
  /** What the profile is for; the orchestrator sees it. */
  useFor: string;
  /** false = switched off in Settings → Agents. */
  enabled: boolean;
  /** Levels of `efforts` switched off in Settings → Agents. */
  disabledEfforts: string[];
}

export interface OrchestratorConfig {
  agentId: string;
  effort: string | null;
  instructionsTemplate: string;
  review: ReviewLevel;
}

export interface ParallelLimits {
  claude: number;
  antigravity: number;
  codex: number;
  custom: number;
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
  disabledProviders: Provider[];
  localModel: LocalModelConfig;
  skillRules: SkillRule[];
  learning: LearningConfig;
}

export interface ProjectCheck {
  exists: boolean;
  isGitRepo: boolean;
}

// Mirrors of src-tauri/src/pty/session.rs.
export type SessionKind = "orchestrator" | "task" | "manual" | "shell";
export type SessionStatus = "running" | "waiting" | "exited";

export interface SessionInfo {
  id: string;
  projectId: string;
  agentId: string | null;
  provider: Provider | null;
  kind: SessionKind;
  /** Plan id of a task or orchestrator session ("<slug>" or "<repo>/<slug>"). */
  planId: string | null;
  step: number | null;
  cwd: string;
  branch: string | null;
  /** Reasoning level the agent was started with. */
  effort: string | null;
  /** Resolved skills and plugin modes (only non-default entries). */
  skills: SkillChoice;
  conversationId: string | null;
  /** The agent conversation has a message, so it can be resumed. */
  hasHistory: boolean;
  status: SessionStatus;
  exitCode: number | null;
  startedAtMs: number;
  title: string;
}

export type ConversationMode =
  | { mode: "new" }
  | { mode: "continue" }
  | { mode: "pick" }
  | { mode: "resume"; id: string };

export interface StartRequest {
  projectId: string;
  /** null = PowerShell. */
  agentId: string | null;
  prompt: string | null;
  conversation: ConversationMode;
  /** true = Windows Terminal instead of a terminal inside 2O. */
  external: boolean;
  cols: number;
  rows: number;
  /** null = the agent's default level. */
  effort?: string | null;
}

export interface RecentConversation {
  id: string;
  projectId: string;
  agentId: string;
  title: string;
  startedAtMs: number;
}

export interface SessionOutput {
  id: string;
  data: string;
}
export * from "./types-config";
export * from "./types-plans";
export * from "./types-git";
export * from "./types-deploy";
export * from "./types-usage";
export * from "./types-restore";
export * from "./types-local";
export * from "./types-skills";
export * from "./types-learning";
