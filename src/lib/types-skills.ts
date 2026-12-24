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

// Mirrors of src-tauri/src/config/skill_rules.rs.
/** Review of the merged code when a wave is closed. */
export type ReviewLevel = "auto" | "off" | "low" | "medium" | "high";

/** Keys: a skill's name or `<plugin>@<marketplace>`; anything not named stays as it is. */
export interface SkillChoice {
  states: Record<string, "on" | "off">;
  modes: Record<string, string>;
}

/** null = every project / every agent profile (model). */
export interface SkillRule extends SkillChoice {
  projectId: string | null;
  agentId: string | null;
}

/** Where a value comes from, weakest first (mirror of src-tauri/src/skills/policy.rs). */
export type SkillSource =
  "default" | "all" | "model" | "project" | "projectModel" | "plan" | "board";

/** Mirror of src-tauri/src/skills/effective.rs. */
export interface EffectiveSkill {
  /** The skill's name or `<plugin>@<marketplace>`. */
  id: string;
  kind: "skill" | "plugin";
  name: string;
  description: string;
  providers: Provider[];
  /** "default" = 2O sets nothing: the user's own setting stays. */
  state: "default" | "on" | "off";
  /** null = not set by 2O, or the plugin is off. */
  level: string | null;
  /** Empty = no levels. */
  levels: string[];
  source: SkillSource;
  /** false = the program cannot switch a skill off for one session (Antigravity). */
  enforced: boolean;
  /** Estimate of what its names and descriptions add to every session. */
  listTokens: number;
}

/** `step` needs `planId` and `projectId`; without `agentId` it means the step's own agent. */
export interface SkillScope {
  projectId?: string | null;
  agentId?: string | null;
  planId?: string | null;
  step?: number | null;
}

/** The human's choice for a plan step (mirror of src-tauri/src/skills/step_choices.rs). */
export interface StepSkills extends SkillChoice {
  projectId: string;
  planId: string;
  step: number;
}
