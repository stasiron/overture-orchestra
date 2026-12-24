import { invoke } from "@tauri-apps/api/core";
import type {
  EffectiveSkill,
  SkillChoice,
  SkillInfo,
  SkillScope,
  StepSkills,
} from "$lib/types-skills";

export const skillsOverview = () => invoke<SkillInfo[]>("skills_overview");

export const skillsEffective = (scope: SkillScope) =>
  invoke<EffectiveSkill[]>("skills_effective", { scope });

export const stepSkillsList = (projectId: string) =>
  invoke<StepSkills[]>("step_skills_list", { projectId });

/** `choice` null = the steps go back to the plan and the rules. */
export const stepSkillsSave = (
  projectId: string,
  planId: string,
  steps: number[],
  choice: SkillChoice | null,
) => invoke<void>("step_skills_save", { projectId, planId, steps, choice });
