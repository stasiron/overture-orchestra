import type {
  CommitSummaryRequest,
  GraphCommit,
  SummaryKey,
  SummaryView,
} from "$lib/types";

/** The commit open in the side panel, with the repository it was picked in. */
export interface CommitSelection {
  projectId: string;
  repo: string;
  hash: string;
}

export const commitRequest = (s: CommitSelection): CommitSummaryRequest => ({
  projectId: s.projectId,
  repo: s.repo,
  hash: s.hash,
});

/** Cache key of a commit summary: `branch` is "" and `headSha` is the full hash. */
export const commitKey = (s: CommitSelection): SummaryKey => ({
  projectId: s.projectId,
  repo: s.repo,
  branch: "",
  headSha: s.hash,
});

export const isMerge = (c: GraphCommit) => c.parents.length > 1;

export const summaryLabel = (c: GraphCommit) =>
  isMerge(c) ? "Summarize merged work" : "Summary";

/** What stands in front of the result: the button, the way to Settings, or nothing. */
export function summaryAction(
  view: SummaryView | undefined,
  enabled: boolean,
): "summarize" | "enable" | "none" {
  if (view && view.state !== "none") return "none";
  return enabled ? "summarize" : "enable";
}

/** The panel stays only for its own project and repository, while the commit is
 *  in the graph and no branch is selected. */
export function keepCommit(
  s: CommitSelection,
  now: {
    projectId: string | null;
    repo: string;
    graph: GraphCommit[];
    branchSelected: boolean;
  },
): boolean {
  return (
    !now.branchSelected &&
    s.projectId === now.projectId &&
    s.repo === now.repo &&
    now.graph.some((c) => c.hash === s.hash)
  );
}
