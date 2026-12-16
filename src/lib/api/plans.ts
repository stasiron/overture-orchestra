import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type {
  OrchestratorRequest,
  Plan,
  ProviderUsage,
  SessionInfo,
  TaskRequest,
} from "$lib/types";

export const plansList = (projectId: string) =>
  invoke<Plan[]>("plans_list", { projectId });

export const orchestratorStart = (req: OrchestratorRequest) =>
  invoke<SessionInfo>("orchestrator_start", { req });

export const taskStart = (req: TaskRequest) =>
  invoke<SessionInfo>("task_start", { req });

export const providerUsage = () => invoke<ProviderUsage[]>("provider_usage");

export const onPlansChanged = (handler: (projectId: string) => void) =>
  listen<{ projectId: string }>("plans-changed", (e) =>
    handler(e.payload.projectId),
  );
