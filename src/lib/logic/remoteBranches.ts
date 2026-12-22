/** Pure helpers for server branches, graph scope defaults, and plain-text diff lines. */
import type { RemoteBranch } from "$lib/types-git-remote";

export type DiffLineKind = "add" | "del" | "hunk" | "meta" | "ctx";
export interface DiffLine {
  kind: DiffLineKind;
  text: string;
}

const META_PREFIXES = [
  "diff ",
  "index ",
  "--- ",
  "+++ ",
  "Binary ",
  "new file",
  "deleted file",
  "rename ",
  "copy ",
  "similarity ",
  "old mode",
  "new mode",
];

/** Default Graph filter: projects with hidden AI show server branches right away. */
export const defaultGraphScope = (hideAi: boolean): "local" | "all" =>
  hideAi ? "all" : "local";

/** "origin/feat/x": the name passed to `checkoutRemote` and matched against `GraphCommit.remoteRefs`. */
export const remoteShortRef = (
  b: Pick<RemoteBranch, "remote" | "name">,
): string => `${b.remote}/${b.name}`;

/** Compact label inside the "On the server" list (omits the default `origin/` prefix). */
export const remoteDisplayName = (
  b: Pick<RemoteBranch, "remote" | "name">,
): string => (b.remote === "origin" ? b.name : `${b.remote}/${b.name}`);

/** Strips `refs/remotes/` for display. */
export const shortRefName = (fullRef: string | null): string =>
  fullRef ? fullRef.replace(/^refs\/remotes\//, "") : "";

/** "+3 −1" against the server's default branch ("" when level). */
export function remoteDistance(
  b: Pick<RemoteBranch, "aheadBase" | "behindBase">,
): string {
  const parts = [];
  if (b.aheadBase) parts.push(`+${b.aheadBase}`);
  if (b.behindBase) parts.push(`−${b.behindBase}`);
  return parts.join(" ");
}

/** Newest first, split into active branches and merged ones (shown collapsed). */
export function splitRemoteBranches(branches: RemoteBranch[]): {
  active: RemoteBranch[];
  merged: RemoteBranch[];
} {
  const sorted = [...branches].sort(
    (a, b) => b.lastCommit.timeMs - a.lastCommit.timeMs,
  );
  const active: RemoteBranch[] = [];
  const merged: RemoteBranch[] = [];
  for (const b of sorted) (b.merged ? merged : active).push(b);
  return { active, merged };
}

/** Matches a `GraphCommit.remoteRefs` entry (`origin/x`) back to its `RemoteBranch`. */
export function findRemoteByShort(
  branches: RemoteBranch[],
  shortRef: string,
): RemoteBranch | undefined {
  return branches.find((b) => remoteShortRef(b) === shortRef);
}

/** Classifies unified diff lines for plain-text rendering (never HTML). */
export function classifyDiffLines(text: string): DiffLine[] {
  if (!text) return [];
  const raw = text.split(/\r?\n/);
  if (raw.length > 0 && raw[raw.length - 1] === "") raw.pop();
  return raw.map((line) => ({ kind: lineKind(line), text: line }));
}

function lineKind(line: string): DiffLineKind {
  if (line.startsWith("@@")) return "hunk";
  if (META_PREFIXES.some((p) => line.startsWith(p))) return "meta";
  if (line.startsWith("+")) return "add";
  if (line.startsWith("-")) return "del";
  return "ctx";
}
