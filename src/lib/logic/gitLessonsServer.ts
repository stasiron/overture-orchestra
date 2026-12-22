/** Lessons for branches and the server; the rest and the rules are in `gitLessons.ts`. */
import type { GitAction } from "./gitCommands";
import type { GitLesson } from "./gitLessons";

/** ORIG_HEAD is only fresh when the command moved the branch, hence the condition. */
const UNDO_MERGE =
  "If Git stopped on conflicts, use Abort merge. If new commits came in and you have not pushed, type git reset --keep ORIG_HEAD right away.";

export const SERVER_LESSONS = {
  fetch: {
    title: "Fetch",
    what: "Downloads new commits and branches from the server, so you can look at them. Forgets server branches that were deleted there.",
    changes:
      "Only your local picture of the server (names like origin/main) and new tags. Your files, your own branches and the server stay the same.",
    undo: "Nothing to undo. Your work is not touched.",
    risk: "safe",
  },
  pull: {
    title: "Pull",
    what: "Downloads new commits and adds them to your current branch. If you also have commits the server does not have, Git stops and leaves your branch as it is.",
    changes:
      "Your branch moves forward to the server's version and your files are updated. The server stays the same.",
    undo: "If new commits came in, type git reset --keep ORIG_HEAD right away.",
    risk: "changes",
  },
  pullMerge: {
    title: "Pull and merge",
    what: "Downloads new commits and joins them with your own. Git stops if both sides changed the same lines, so you can resolve the conflicts.",
    changes:
      "Your branch gets the server's commits, usually with an extra merge commit, and your files are updated. The server stays the same.",
    undo: UNDO_MERGE,
    risk: "changes",
  },
  push: {
    title: "Push",
    what: "Sends the commits of your current branch to the server. The first push also links your branch with its copy there. Git refuses if the server has commits you do not have.",
    changes:
      "The branch on the server gets your commits and others can see them. Your files and your branch stay the same.",
    undo: "There is no simple undo, because others may already have your commits. Use Revert on a commit and push again.",
    risk: "changes",
  },
  newBranch: {
    title: "New branch",
    what: "Creates a branch that starts at your current commit and switches to it.",
    changes:
      "You get a new branch on this computer. Your files stay the same and uncommitted changes come with you. The server does not know the branch until you push it.",
    undo: "Switch back to the previous branch. To delete an unused new one, type git branch -d and its name.",
    risk: "changes",
  },
  switch: {
    title: "Switch branch",
    what: "Moves you to another branch.",
    changes:
      "Your files change to that branch's version. Uncommitted changes come with you, and Git refuses to switch if they would be overwritten. The server stays the same.",
    undo: "Switch back to the previous branch.",
    risk: "changes",
  },
  checkoutRemote: {
    title: "Check out a server branch",
    what: "Creates your own copy of a branch from the server, linked to it, and switches to it. If you already have a copy, Git only switches to it; use Pull to update it.",
    changes:
      "Your files change to that branch's version. Uncommitted changes come with you, and Git refuses to switch if they would be overwritten. The server stays the same.",
    undo: "Switch back to the previous branch. The copy can stay.",
    risk: "changes",
  },
  mergeBase: {
    title: "Merge the base branch",
    what: "Brings the commits of the base branch into your current branch, as of the last fetch. Git stops if both sides changed the same lines, so you can resolve the conflicts.",
    changes:
      "Your branch gets those commits, usually with an extra merge commit, and your files are updated. The base branch and the server stay the same.",
    undo: UNDO_MERGE,
    risk: "changes",
  },
  clone: {
    title: "Clone",
    what: "Downloads a project with its whole history into its new, empty folder. Git may ask you to log in.",
    changes:
      "The folder gets the project's files and its default branch, linked to the server. The server stays the same.",
    undo: "Remove the project from 2O and delete its folder.",
    risk: "changes",
  },
} satisfies Partial<Record<GitAction, GitLesson>>;
