import type {
  BranchInfo,
  Plan,
  RepoSnapshot,
  SummaryKey,
  SummaryRequest,
  SummaryView,
} from "$lib/types";

export interface SummaryDisplay {
  kind: "none" | "pending" | "done" | "error";
  text: string;
  title: string;
  model: string | null;
}

const MAX_ERR = 80;

/** Key matching a branch summary by branch name and head commit (same as backend events). */
export const summaryId = (branch: string, headSha: string): string =>
  `${branch}\0${headSha}`;

/** Branches worth summarizing: unmerged, ahead of a known base, with own commits. */
export function canSummarize(b: BranchInfo): boolean {
  return !!b.base && !b.mergedIntoBase && b.aheadBase > 0 && b.head.length > 0;
}

/** Keys to fetch cached/pending summaries for all eligible branches in the snapshots. */
export function summaryKeysFor(
  projectId: string,
  snaps: RepoSnapshot[],
): SummaryKey[] {
  const seen = new Set<string>();
  const out: SummaryKey[] = [];
  for (const s of snaps) {
    for (const b of s.branches) {
      if (!canSummarize(b)) continue;
      const id = summaryId(b.name, b.head);
      if (seen.has(id)) continue;
      seen.add(id);
      out.push({ projectId, repo: s.repo, branch: b.name, headSha: b.head });
    }
  }
  return out;
}

/** Builds a `SummaryRequest` for one branch, attaching plan step context when linked. */
export function buildSummaryRequest(
  projectId: string,
  repo: string,
  b: BranchInfo,
  plans: Plan[],
): SummaryRequest | null {
  if (!canSummarize(b) || !b.base) return null;
  const plan = b.task ? plans.find((p) => p.id === b.task?.planId) : undefined;
  const step = b.task
    ? plan?.steps.find((s) => s.id === b.task?.step)
    : undefined;
  return {
    projectId,
    repo,
    branch: b.name,
    base: b.base,
    headSha: b.head,
    stepTitle: step?.title ?? b.task?.stepTitle ?? "",
    stepTask: step?.task ?? "",
    planId: b.task?.planId ?? null,
    step: b.task?.step ?? null,
  };
}

/** Eligible branches that have no summary (nor pending/error state) for their current head. */
export function branchesToSummarize(
  projectId: string,
  snaps: RepoSnapshot[],
  plans: Plan[],
  existing: ReadonlyMap<string, SummaryView>,
  enabled: boolean,
): SummaryRequest[] {
  if (!enabled) return [];
  const seen = new Set<string>();
  const out: SummaryRequest[] = [];
  for (const s of snaps) {
    for (const b of s.branches) {
      if (!canSummarize(b)) continue;
      const id = summaryId(b.name, b.head);
      if (seen.has(id)) continue;
      const view = existing.get(id);
      if (view && view.state !== "none") continue;
      const req = buildSummaryRequest(projectId, s.repo, b, plans);
      if (!req) continue;
      seen.add(id);
      out.push(req);
    }
  }
  return out;
}

/** First non-empty line of a summary error, clipped to stay compact in the UI. */
export function shortSummaryError(error: string | null | undefined): string {
  const first = (error ?? "")
    .split(/\r?\n/)
    .map((l) => l.trim())
    .find(Boolean);
  if (!first) return "Summary failed";
  return first.length > MAX_ERR ? `${first.slice(0, MAX_ERR - 1)}…` : first;
}

/** Translates a backend `SummaryView` into display state, compact text and hover tooltip. */
export function summaryDisplay(view: SummaryView | undefined): SummaryDisplay {
  if (!view || view.state === "none") {
    return { kind: "none", text: "", title: "", model: null };
  }
  if (view.state === "pending") {
    return {
      kind: "pending",
      text: "Summarizing…",
      title: "Summarizing…",
      model: view.model,
    };
  }
  if (view.state === "done" && view.text) {
    return {
      kind: "done",
      text: view.text,
      title: view.model ? `${view.text}\n(${view.model})` : view.text,
      model: view.model,
    };
  }
  if (view.state === "error") {
    const full = view.error?.trim() || "Summary failed";
    return {
      kind: "error",
      text: shortSummaryError(full),
      title: full,
      model: view.model,
    };
  }
  return { kind: "none", text: "", title: "", model: null };
}
