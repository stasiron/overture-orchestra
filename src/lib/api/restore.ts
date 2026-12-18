import { invoke } from "@tauri-apps/api/core";
import type { OpenSession, RestoreResult } from "$lib/types";

export const restorePending = () => invoke<OpenSession[]>("restore_pending");

export const restoreSessions = (items: OpenSession[]) =>
  invoke<RestoreResult[]>("restore_sessions", { items });

export const restoreDismiss = () => invoke<void>("restore_dismiss");
