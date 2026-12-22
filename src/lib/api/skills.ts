import { invoke } from "@tauri-apps/api/core";
import type { SkillInfo } from "$lib/types-skills";

export const skillsOverview = () => invoke<SkillInfo[]>("skills_overview");
