import { invoke } from "@tauri-apps/api/core";
import type { DeployOverview } from "$lib/types";

/** Environments, releases, tags and plan notes of one repository; cached a minute unless `force`. */
export const deployOverview = (
  projectId: string,
  repo: string,
  force: boolean,
) => invoke<DeployOverview>("deploy_overview", { projectId, repo, force });
