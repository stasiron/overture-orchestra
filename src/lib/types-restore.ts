import type { Provider, SessionKind } from "./types";

// Mirrors of src-tauri/src/restore/{mod.rs, start.rs}.
export interface OpenSession {
  sessionId: string;
  projectId: string;
  agentId: string | null;
  provider: Provider | null;
  kind: SessionKind;
  planId: string | null;
  step: number | null;
  cwd: string;
  branch: string | null;
  title: string;
  conversationId: string | null;
  hasHistory: boolean;
  effort: string | null;
  closedAtMs: number;
}

export interface RestoreResult {
  title: string;
  ok: boolean;
  /** Empty when restored; otherwise why the session was skipped. */
  message: string;
}
