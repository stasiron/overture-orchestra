import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AgyUsage,
  RecentConversation,
  SessionInfo,
  SessionOutput,
  StartRequest,
  UsageReport,
} from "$lib/types";

/** Starts in 2O (returns the session) or in Windows Terminal (returns null). */
export const sessionStart = (req: StartRequest) =>
  invoke<SessionInfo | null>("session_start", { req });

/** Continues the session's conversation in Windows Terminal and closes it here. */
export const sessionPopOut = (id: string) =>
  invoke<void>("session_pop_out", { id });

export const conversationsRecent = (projectId: string) =>
  invoke<RecentConversation[]>("conversations_recent", { projectId });

export const sessionWrite = (id: string, data: string) =>
  invoke<void>("session_write", { id, data });

export const sessionResize = (id: string, cols: number, rows: number) =>
  invoke<void>("session_resize", { id, cols, rows });

export const sessionKill = (id: string) => invoke<void>("session_kill", { id });

export const sessionsList = () => invoke<SessionInfo[]>("sessions_list");

export const sessionSnapshot = (id: string) =>
  invoke<string | null>("session_snapshot", { id });

export const onSessionOutput = (
  cb: (e: SessionOutput) => void,
): Promise<UnlistenFn> =>
  listen<SessionOutput>("session-output", (e) => cb(e.payload));

export const onSessionStatus = (
  cb: (info: SessionInfo) => void,
): Promise<UnlistenFn> =>
  listen<SessionInfo>("session-status", (e) => cb(e.payload));

/** Context and limit reports of Claude sessions started in 2O. */
export const sessionsUsage = () => invoke<UsageReport[]>("sessions_usage");

/** Antigravity plan limits from `agy usage --json` (no tokens used). */
export const agyUsage = () => invoke<AgyUsage>("agy_usage");
