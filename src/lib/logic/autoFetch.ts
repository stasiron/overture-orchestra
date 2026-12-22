/** Pure decision and label helpers for automatic background `git fetch`. */
import { ago } from "./gitLabels";

export const AUTO_FETCH_MS = 5 * 60 * 1000;
export const MAX_FETCH_FAILURES = 3;

export interface AutoFetchInput {
  hasProject: boolean;
  autoFetch: boolean;
  visible: boolean;
  running: boolean;
  failures: number;
  lastAttemptMs: number | null;
  now: number;
}

export interface FetchStatusInput {
  fetching: boolean;
  error: string | null;
  paused: boolean;
  lastFetchMs: number | null;
  now: number;
}

export interface FetchStatusView {
  text: string;
  hint: string;
  isError: boolean;
}

/** Whether automatic fetch should start right now for the selected project. */
export function shouldAutoFetch(s: AutoFetchInput): boolean {
  if (!s.hasProject || !s.autoFetch || !s.visible || s.running) return false;
  if (s.failures >= MAX_FETCH_FAILURES) return false;
  if (s.lastAttemptMs === null) return true;
  return s.now - s.lastAttemptMs >= AUTO_FETCH_MS;
}

/** Single-line error for the toolbar next to Fetch; the full text stays in the tooltip. */
export function shortFetchError(raw: string): string {
  const cleaned = raw
    .replace(/^git\s+fetch\s+failed:\s*/i, "")
    .replace(/^(fatal|error):\s*/i, "");
  const line =
    cleaned
      .split(/\r?\n/)
      .map((l) => l.trim())
      .find(Boolean) ?? "Fetch failed";
  return line.length > 56 ? `${line.slice(0, 55)}…` : line;
}

/** Text shown next to the Fetch button: "Fetched N min ago", "Fetching…", or a short error. */
export function fetchStatusView(s: FetchStatusInput): FetchStatusView | null {
  if (s.fetching) {
    return {
      text: "Fetching…",
      hint: "Downloading server branches",
      isError: false,
    };
  }
  if (s.error) {
    const suffix = s.paused
      ? "\nAuto-fetch paused after 3 errors — click Fetch to retry."
      : "";
    return {
      text: shortFetchError(s.error),
      hint: `${s.error}${suffix}`,
      isError: true,
    };
  }
  if (s.lastFetchMs !== null) {
    return {
      text: `Fetched ${ago(s.lastFetchMs, s.now)}`,
      hint: new Date(s.lastFetchMs).toLocaleString(),
      isError: false,
    };
  }
  return null;
}
