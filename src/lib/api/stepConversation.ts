import { invoke } from "@tauri-apps/api/core";
import type { ContinueRequest, SessionInfo } from "$lib/types";

/** Reopens the step's last agent conversation in its worktree. */
export const stepConversationContinue = (req: ContinueRequest) =>
  invoke<SessionInfo>("step_conversation_continue", { req });
