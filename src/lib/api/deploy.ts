import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import type { DeployOverview } from "$lib/types";

/** Environments, releases, tags and plan notes of one repository; cached a minute unless `force`. */
export const deployOverview = (
  projectId: string,
  repo: string,
  force: boolean,
) => invoke<DeployOverview>("deploy_overview", { projectId, repo, force });

/** Opens a deployment's page in the default browser. */
export const openLink = (url: string) => openUrl(url);
