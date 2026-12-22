import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  CommitSummaryRequest,
  Hardware,
  LocalModels,
  SummaryKey,
  SummaryRequest,
  SummaryView,
} from "$lib/types";

export const hardwareInfo = () => invoke<Hardware>("hardware_info");

export const localModels = () => invoke<LocalModels>("local_models");

export const summaryGet = (keys: SummaryKey[]) =>
  invoke<SummaryView[]>("summary_get", { keys });

export const summaryRequest = (req: SummaryRequest, force = false) =>
  invoke<SummaryView>("summary_request", { req, force });

export const commitSummaryRequest = (
  req: CommitSummaryRequest,
  force = false,
) => invoke<SummaryView>("commit_summary_request", { req, force });

export const onSummaryUpdated = (
  cb: (view: SummaryView) => void,
): Promise<UnlistenFn> =>
  listen<SummaryView>("summary-updated", (e) => cb(e.payload));
