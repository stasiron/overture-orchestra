import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  ChatRequest,
  CommitSummaryRequest,
  Hardware,
  LocalAnswer,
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

/** Resolves with `pending`; the text comes with `onLocalAnswer` (id `terminal:<sessionId>`). */
export const terminalSummary = (
  projectId: string,
  sessionId: string,
  title: string,
  text: string,
) =>
  invoke<LocalAnswer>("terminal_summary", {
    projectId,
    sessionId,
    title,
    text,
  });

/** Resolves with `pending`; the answer comes with `onLocalAnswer` (id `req.id`). */
export const chatSend = (req: ChatRequest) =>
  invoke<LocalAnswer>("chat_send", { req });

export const onLocalAnswer = (
  cb: (answer: LocalAnswer) => void,
): Promise<UnlistenFn> =>
  listen<LocalAnswer>("local-answer", (e) => cb(e.payload));
