import type { SessionInfo } from "$lib/types";

export const MAP_PROMPT = "/understand";
export const BUILD_MAP_NOTE =
  "The first run reads the whole project and can use many tokens";
export const VIEWER_TIMEOUT_MS = 60_000;
export const VIEWER_POLL_MS = 400;

export type WaitOutcome =
  { ok: true } | { ok: false; reason: "closed" | "timeout" };

export interface WaitOptions {
  timeoutMs?: number;
  pollMs?: number;
  isAlive: () => boolean;
  probe?: (url: string) => Promise<boolean>;
  sleep?: (ms: number) => Promise<void>;
  now?: () => number;
}

/** Whether the viewer's terminal session is still running or waiting. */
export function viewerSessionAlive(
  sessions: Pick<SessionInfo, "id" | "status">[],
  sessionId: string | null,
): boolean {
  if (!sessionId) return false;
  const session = sessions.find((s) => s.id === sessionId);
  return !!session && session.status !== "exited";
}

/** Formats an ISO timestamp from knowledge-graph.json as local YYYY-MM-DD HH:MM. */
export function formatAnalyzedAt(iso: string | null): string | null {
  if (!iso) return null;
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso;
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`;
}

/** Human label for how far HEAD moved since the graph was built. */
export function commitsBehindLabel(
  commitsBehind: number | null,
): string | null {
  if (commitsBehind === null) return null;
  if (commitsBehind === 0) return "Up to date";
  return commitsBehind === 1
    ? "1 commit behind"
    : `${commitsBehind} commits behind`;
}

/** Probes the local viewer server; resolves true once the port responds. */
export async function probeViewerUrl(
  url: string,
  limitMs = 2_000,
): Promise<boolean> {
  const ac = new AbortController();
  const timer = setTimeout(() => ac.abort(), limitMs);
  try {
    await fetch(url, { mode: "no-cors", cache: "no-store", signal: ac.signal });
    return true;
  } catch {
    return false;
  } finally {
    clearTimeout(timer);
  }
}

/** Waits up to `timeoutMs` for the viewer URL to respond, stopping early if its session ends. */
export async function waitForViewer(
  url: string,
  opts: WaitOptions,
): Promise<WaitOutcome> {
  const timeoutMs = opts.timeoutMs ?? VIEWER_TIMEOUT_MS;
  const pollMs = opts.pollMs ?? VIEWER_POLL_MS;
  const probe = opts.probe ?? probeViewerUrl;
  const sleep = opts.sleep ?? ((ms) => new Promise((r) => setTimeout(r, ms)));
  const now = opts.now ?? (() => Date.now());
  const deadline = now() + timeoutMs;

  while (true) {
    if (!opts.isAlive()) return { ok: false, reason: "closed" };
    if (await probe(url)) {
      return opts.isAlive() ? { ok: true } : { ok: false, reason: "closed" };
    }
    if (!opts.isAlive()) return { ok: false, reason: "closed" };
    const remaining = deadline - now();
    if (remaining <= 0) return { ok: false, reason: "timeout" };
    await sleep(Math.min(pollMs, remaining));
  }
}
