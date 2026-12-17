import type { BranchInfo, PrInfo } from "$lib/types";

const KINDS = ["feat", "fix", "docs", "refactor", "test"];

/** CSS variable for a commit type chip. */
export const kindColor = (kind: string | null) =>
  `var(--kind-${kind && KINDS.includes(kind) ? kind : "other"})`;

/** "+3 −1" against the base ("" when level). */
export function distance(b: BranchInfo): string {
  const parts = [];
  if (b.aheadBase) parts.push(`+${b.aheadBase}`);
  if (b.behindBase) parts.push(`−${b.behindBase}`);
  return parts.join(" ");
}

/** "↑1 ↓2" against the upstream, "upstream gone", or "" without one. */
export function upstreamText(b: BranchInfo): string {
  if (b.upstreamGone) return "upstream gone";
  if (!b.upstream) return "";
  const parts = [];
  if (b.aheadUpstream) parts.push(`↑${b.aheadUpstream}`);
  if (b.behindUpstream) parts.push(`↓${b.behindUpstream}`);
  return parts.join(" ") || "in sync";
}

export const prFor = (b: BranchInfo, prs: PrInfo[]) =>
  prs.find((p) => p.head === b.name);

/** "3 min ago", "2 h ago", "5 d ago". */
export function ago(ms: number, now: number): string {
  const min = Math.max(0, Math.round((now - ms) / 60000));
  if (min < 60) return `${min} min ago`;
  if (min < 48 * 60) return `${Math.round(min / 60)} h ago`;
  return `${Math.round(min / 1440)} d ago`;
}
