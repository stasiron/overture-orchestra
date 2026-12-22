import { invoke } from "@tauri-apps/api/core";
import type { Project } from "$lib/types";
import type { WorkStatus } from "$lib/types-git-work";

export const gitWorkStatus = (r: { projectId: string; repo: string }) =>
  invoke<WorkStatus>("git_work_status", r);

/** Creates the empty folder `<parent>/<name>` and adds it as a project. */
export const projectCloneTarget = (parent: string, name: string) =>
  invoke<Project>("project_clone_target", { parent, name });
