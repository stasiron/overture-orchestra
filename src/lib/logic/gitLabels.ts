import type { GitHubStatus, BranchInfo, PrInfo } from "$lib/types";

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

/** "in progress · 6 files" for a worktree with uncommitted work, else "". */
export function workText(b: { uncommitted: number }): string {
  if (!b.uncommitted) return "";
  return `in progress · ${b.uncommitted} file${b.uncommitted === 1 ? "" : "s"}`;
}

/** "3 min ago", "2 h ago", "5 d ago". */
export function ago(ms: number, now: number): string {
  const min = Math.max(0, Math.round((now - ms) / 60000));
  if (min < 60) return `${min} min ago`;
  if (min < 48 * 60) return `${Math.round(min / 60)} h ago`;
  return `${Math.round(min / 1440)} d ago`;
}

/** Toolbar badge for the GitHub connection: text, what to do about it, and whether it is fine. */
export function githubBadge(s: GitHubStatus | null): {
  text: string;
  hint: string;
  ok: boolean;
} {
  const remote = s?.remote ?? "";
  switch (s?.state) {
    case "connected":
      return {
        text: `GitHub: ${remote}`,
        hint: "Pull requests and CI are shown",
        ok: true,
      };
    case "off":
      return {
        text: "GitHub off",
        hint: `Switched off in the project settings${remote ? ` (remote ${remote})` : ""}`,
        ok: false,
      };
    case "noRemote":
      return {
        text: "No GitHub remote",
        hint: "This repository has no github.com remote; Git works without it",
        ok: false,
      };
    case "noCli":
      return {
        text: "gh not installed",
        hint: `Install the GitHub CLI (gh) to see pull requests of ${remote}`,
        ok: false,
      };
    case "signedOut":
      return {
        text: "gh signed out",
        hint: `Run "gh auth login" in a terminal to see pull requests of ${remote}`,
        ok: false,
      };
    default:
      return { text: "GitHub: checking…", hint: "", ok: false };
  }
}
