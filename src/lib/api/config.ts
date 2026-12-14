import { invoke } from "@tauri-apps/api/core";
import type { AppConfig, Project, ProjectCheck } from "$lib/types";

export const configGet = () => invoke<AppConfig>("config_get");

export const configSave = (cfg: AppConfig) =>
  invoke<void>("config_save", { cfg });

export const configWarnings = () => invoke<string[]>("config_warnings");

export const projectCheck = (path: string) =>
  invoke<ProjectCheck>("project_check", { path });

export const projectAdd = (path: string) =>
  invoke<Project>("project_add", { path });

export const projectUpdate = (project: Project) =>
  invoke<void>("project_update", { project });

export const projectRemove = (id: string) =>
  invoke<void>("project_remove", { id });
