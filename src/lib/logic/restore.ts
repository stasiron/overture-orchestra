import type { OpenSession, Project, RestoreResult } from "$lib/types";

export interface RestoreGroup {
  projectId: string;
  projectName: string;
  items: OpenSession[];
}

/** Groups pending sessions by project, sorted alphabetically by project name. */
export function groupByProject(
  items: OpenSession[],
  projects: Pick<Project, "id" | "name">[],
): RestoreGroup[] {
  const names = new Map(projects.map((p) => [p.id, p.name]));
  const buckets = new Map<string, OpenSession[]>();
  for (const item of items) {
    const list = buckets.get(item.projectId);
    if (list) list.push(item);
    else buckets.set(item.projectId, [item]);
  }
  return [...buckets.entries()]
    .map(([projectId, groupItems]) => ({
      projectId,
      projectName: names.get(projectId) ?? "Unknown project",
      items: groupItems,
    }))
    .sort((a, b) =>
      a.projectName.localeCompare(b.projectName, undefined, {
        sensitivity: "base",
      }),
    );
}

/** Short count text, e.g. "5 sessions in 2 projects" or "1 session in 1 project". */
export function restoreSummary(items: OpenSession[]): string {
  if (items.length === 0) return "";
  const projects = new Set(items.map((s) => s.projectId)).size;
  const sWord = items.length === 1 ? "session" : "sessions";
  const pWord = projects === 1 ? "project" : "projects";
  return `${items.length} ${sWord} in ${projects} ${pWord}`;
}

/** Banner sentence shown above the workspace when sessions can be restored. */
export function restoreHeadline(items: OpenSession[]): string {
  if (items.length === 0) return "";
  const verb = items.length === 1 ? "was" : "were";
  return `${restoreSummary(items)} ${verb} open when 2O closed.`;
}

/** Only sessions that could not be reopened, with their skip reasons. */
export function skippedResults(results: RestoreResult[]): RestoreResult[] {
  return results.filter((r) => !r.ok);
}

/** Filters pending sessions to the ones checked in the chooser. */
export function selectedSessions(
  items: OpenSession[],
  selectedIds: Set<string>,
): OpenSession[] {
  return items.filter((s) => selectedIds.has(s.sessionId));
}

/** Secondary metadata for one row in the chooser (step, branch, or shell). */
export function sessionMeta(s: OpenSession): string {
  const parts: string[] = [];
  if (s.step !== null) parts.push(`Step ${s.step}`);
  if (s.branch) parts.push(s.branch);
  else if (s.kind === "shell") parts.push("PowerShell");
  return parts.join(" · ");
}
