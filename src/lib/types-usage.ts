// Mirrors of src-tauri/src/usage/mod.rs (from Claude Code's status line).
export interface Limit {
  usedPct: number;
  resetsAtMs: number | null;
}

export interface UsageReport {
  sessionId: string;
  conversationId: string | null;
  contextUsedPct: number | null;
  contextSize: number | null;
  fiveHour: Limit | null;
  sevenDay: Limit | null;
  /** Tokens of the whole conversation so far (Claude and agy status lines). */
  inputTokens?: number | null;
  outputTokens?: number | null;
  /** Claude Code's estimate at API list prices, for the session and at its last prompt. */
  costUsd?: number | null;
  turnStartUsd?: number | null;
  /** Time spent waiting for the model. */
  apiMs?: number | null;
  /** The ponytail level chosen in this session; null until then. */
  ponytail?: string | null;
  atMs: number;
}

// Mirrors of src-tauri/src/usage/agy.rs (from `agy usage --json`).
export interface AgyGroup {
  name: string;
  fiveHour: Limit | null;
  weekly: Limit | null;
}

export interface AgyUsage {
  groups: AgyGroup[];
  atMs: number;
}
