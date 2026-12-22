/** The Changes panel and commit buttons: file groups, what each button gets, what a commit is. */
import { sameFolder } from "./gitTerminal";
import type { GraphCommit } from "$lib/types-git";
import type { ChangedFile } from "$lib/types-git-work";

export type FileGroupId = "conflict" | "staged" | "unstaged" | "new";
export interface FileEntry {
  /** Group and path: a file with staged and unstaged changes has two entries. */
  key: string;
  group: FileGroupId;
  path: string;
  oldPath: string | null;
  letter: string;
}
export interface FileGroup {
  id: FileGroupId;
  title: string;
  entries: FileEntry[];
}

const TITLES: [FileGroupId, string][] = [
  ["conflict", "Conflicts"],
  ["staged", "Staged"],
  ["unstaged", "Not staged"],
  ["new", "New"],
];

function entriesOf(f: ChangedFile): FileEntry[] {
  const entry = (group: FileGroupId, letter: string): FileEntry => ({
    key: `${group}:${f.path}`,
    group,
    path: f.path,
    oldPath: f.oldPath,
    letter,
  });
  if (f.conflicted) return [entry("conflict", "!")];
  if (f.untracked) return [entry("new", "+")];
  return [
    ...(f.staged ? [entry("staged", f.staged)] : []),
    ...(f.unstaged ? [entry("unstaged", f.unstaged)] : []),
  ];
}

export function groupFiles(files: ChangedFile[]): FileGroup[] {
  const all = files.flatMap(entriesOf);
  return TITLES.map(([id, title]) => ({
    id,
    title,
    entries: all.filter((e) => e.group === id),
  })).filter((g) => g.entries.length > 0);
}

/** A rename is two paths for Git: staging or unstaging only the new one leaves half of it. */
const paths = (entries: FileEntry[]) => [
  ...new Set(
    entries.flatMap((e) =>
      e.letter === "R" && e.oldPath ? [e.oldPath, e.path] : [e.path],
    ),
  ),
];

/** `git restore` brings back changed and deleted files. A new one (also `git add -N`) has
 *  nothing to go back to and could be emptied. */
const RESTORABLE = new Set(["M", "D", "T"]);

export function selectedFiles(groups: FileGroup[], selected: Set<string>) {
  const picked = groups
    .flatMap((g) => g.entries)
    .filter((e) => selected.has(e.key));
  return {
    stage: paths(picked.filter((e) => e.group !== "staged")),
    unstage: paths(picked.filter((e) => e.group === "staged")),
    discard: picked
      .filter((e) => e.group === "unstaged" && RESTORABLE.has(e.letter))
      .map((e) => e.path),
  };
}

/** Drops ticks of entries that are gone, so a file does not come back already ticked. */
export function keepSelected(groups: FileGroup[], selected: Set<string>) {
  const keys = new Set(groups.flatMap((g) => g.entries.map((e) => e.key)));
  return new Set([...selected].filter((key) => keys.has(key)));
}

/** True when the project folder lies below a repository's top folder. Git lists files from the
 *  top, but the commands run in the project folder, so a path could name a different file. */
export function insideBiggerRepo(worktrees: string[], folder: string): boolean {
  if (worktrees.some((w) => sameFolder(w, folder))) return false;
  const slashed = (p: string) =>
    `${p.replaceAll("\\", "/").replace(/\/+$/, "")}/`.toLowerCase();
  return worktrees.some((w) => slashed(folder).startsWith(slashed(w)));
}

/** A commit older than the graph counts as plain: `git revert` then refuses a merge itself. */
export const isMergeCommit = (
  graph: Pick<GraphCommit, "hash" | "parents">[],
  hash: string,
) => (graph.find((c) => c.hash === hash)?.parents.length ?? 0) > 1;

/** Where HEAD is; `subject` is null when it is not known (detached HEAD). */
export interface HeadMark {
  branch: string | null;
  head: string | null;
  subject: string | null;
}

/** The commit was made: HEAD moved on the same branch, to a commit with this message.
 *  `includes`, because a hook may add a ticket number. */
export function commitDone(
  before: HeadMark,
  after: HeadMark,
  message: string,
): boolean {
  const subject = message.trim().split(/\r?\n/)[0].trim();
  return (
    before.branch === after.branch &&
    after.head !== null &&
    after.head !== before.head &&
    (after.subject === null || after.subject.includes(subject))
  );
}
