/**
 * The Git command behind each button. It goes straight into a PowerShell terminal, so every value
 * passes `gitQuote.ts`. Never add `--force`, `--hard`, `clean`, `rebase` or `branch -D` here.
 */
import {
  BAD_REMOTE,
  BAD_REPO,
  TOO_MANY,
  checkHash,
  messageFlags,
  quoteBranch,
  quoteFiles,
  quotePath,
  quoteUrl,
  type Quoted,
} from "./gitQuote";

export const GIT_ACTIONS = [
  "fetch",
  "pull",
  "pullMerge",
  "push",
  "stage",
  "stageAll",
  "unstage",
  "commit",
  "stash",
  "stashPop",
  "newBranch",
  "switch",
  "checkoutRemote",
  "mergeBase",
  "abortMerge",
  "undoCommit",
  "revert",
  "discard",
  "clone",
] as const;

export type GitAction = (typeof GIT_ACTIONS)[number];

export type GitCommand =
  | { ok: true; action: GitAction; command: string }
  | { ok: false; error: string };

/** Each action reads only its own fields; a missing one is refused like a bad value. */
export interface GitInput {
  /** push: current branch; newBranch, switch: `x`; checkoutRemote, mergeBase: `origin/x`. */
  branch?: string | null;
  /** push: the branch on the server that the current one is linked to, if any. */
  upstream?: string | null;
  /** push without `upstream`: the server's name, `origin` when not given. */
  remote?: string;
  /** checkoutRemote: the local branch that already belongs to `branch`, if any. */
  local?: string | null;
  /** stage, unstage, discard: paths relative to the repository. */
  files?: string[];
  /** commit, stash. Lines below the first one become the description. */
  message?: string;
  /** revert. */
  hash?: string;
  /** clone. */
  url?: string;
}

export const TOO_LONG = "This command is too long, shorten the text";
const MAX_LENGTH = 6000;

const fixed = (value: string) => (): Quoted => ({ ok: true, value });

const after = (start: string, rest: Quoted): Quoted =>
  rest.ok ? { ok: true, value: `${start} ${rest.value}` } : rest;

const onBranch = (start: string) => (input: GitInput) =>
  after(start, quoteBranch(input.branch ?? ""));

const onFiles = (start: string) => (input: GitInput) => {
  const files = quoteFiles(input.files ?? []);
  const literal = files.ok && files.literal ? "--literal-pathspecs " : "";
  return after(`${literal}${start} --`, files);
};

const withMessage = (start: string, message = "") =>
  after(start, messageFlags(message));

function push(input: GitInput): Quoted {
  if (input.upstream) return { ok: true, value: "push" };
  const remote = quoteBranch(input.remote ?? "origin", BAD_REMOTE);
  if (!remote.ok) return remote;
  return onBranch(`push -u ${remote.value}`)(input);
}

/** What follows `git` for each action. */
const BUILDERS: Record<GitAction, (input: GitInput) => Quoted> = {
  fetch: fixed("fetch --prune"),
  pull: fixed("pull --ff-only"),
  pullMerge: fixed("pull --no-rebase --no-edit"),
  push,
  stage: onFiles("add"),
  stageAll: fixed("add -A"),
  unstage: onFiles("restore --staged"),
  commit: (input) => withMessage("commit", input.message),
  // `git stash push` takes one message, so its lines are joined.
  stash: (input) =>
    withMessage("stash push -u", input.message?.replace(/\s*\n\s*/g, " ")),
  stashPop: fixed("stash pop"),
  newBranch: onBranch("switch -c"),
  switch: onBranch("switch"),
  checkoutRemote: (input) =>
    input.local
      ? after("switch", quoteBranch(input.local))
      : onBranch("switch --track")(input),
  mergeBase: onBranch("merge --no-edit"),
  abortMerge: fixed("merge --abort"),
  undoCommit: fixed("reset --soft HEAD~1"),
  revert: (input) => after("revert --no-edit", checkHash(input.hash ?? "")),
  discard: onFiles("restore"),
  clone: (input) => {
    const url = quoteUrl(input.url ?? "");
    return url.ok ? { ok: true, value: `clone ${url.value} .` } : url;
  },
};

/** `repo`: "" for the project folder, else the submodule path inside it. */
export function gitCommand(
  action: GitAction,
  input: GitInput,
  repo: string,
): GitCommand {
  const folder = repo === "" ? null : quotePath(repo, BAD_REPO);
  if (folder && !folder.ok) return folder;
  const built = BUILDERS[action](input);
  if (!built.ok) return built;
  const git = folder ? `git -C ${folder.value}` : "git";
  const command = `${git} ${built.value}`;
  if (command.length > MAX_LENGTH) {
    return { ok: false, error: input.files?.length ? TOO_MANY : TOO_LONG };
  }
  return { ok: true, action, command };
}
