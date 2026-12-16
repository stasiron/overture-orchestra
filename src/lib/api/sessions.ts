import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { SessionInfo, SessionOutput } from "$lib/types";

/** agentId null = PowerShell. Starts in the project's folder. */
export const sessionStartManual = (
  projectId: string,
  agentId: string | null,
  prompt: string | null,
  cols: number,
  rows: number,
) =>
  invoke<SessionInfo>("session_start_manual", {
    projectId,
    agentId,
    prompt,
    cols,
    rows,
  });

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
