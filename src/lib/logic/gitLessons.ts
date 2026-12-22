/**
 * What each Git button does, in plain words. Fixed texts, not written by a model: each one describes
 * the exact command and flags in `gitCommands.ts`, so change both together.
 */
import type { GitAction } from "./gitCommands";
import { SERVER_LESSONS } from "./gitLessonsServer";

export interface GitLesson {
  title: string;
  /** What the command does. */
  what: string;
  /** What will be different, and where: your files, your branch, the server. */
  changes: string;
  /** How to go back. */
  undo: string;
  /** `danger` always asks before it runs. */
  risk: "safe" | "changes" | "danger";
}

const LESSONS: Record<GitAction, GitLesson> = {
  ...SERVER_LESSONS,
  stage: {
    title: "Stage files",
    what: "Marks the selected files, as they are now, for the next commit. If you edit a file later, stage it again.",
    changes:
      "Only the list of changes for the next commit. Your files, your branch and the server stay the same.",
    undo: "Use Unstage.",
    risk: "safe",
  },
  stageAll: {
    title: "Stage all",
    what: "Marks every new, changed and deleted file in the repository for the next commit. Ignored files are left out.",
    changes:
      "Only the list of changes for the next commit. Your files, your branch and the server stay the same.",
    undo: "Use Unstage on the files you do not want in the commit.",
    risk: "safe",
  },
  unstage: {
    title: "Unstage files",
    what: "Takes the selected files out of the next commit.",
    changes:
      "Only the list of changes for the next commit. Your files keep all their edits.",
    undo: "Stage the files again. This stages them as they are now, not as they were when you first staged them.",
    risk: "safe",
  },
  commit: {
    title: "Commit",
    what: "Saves the staged changes as a new commit with your message.",
    changes:
      "Your current branch gets one new commit. Changes you did not stage stay in your files. The server gets nothing until you push.",
    undo: "Before you push, use Undo last commit. After you push, use Revert.",
    risk: "changes",
  },
  stash: {
    title: "Stash",
    what: "Puts your uncommitted changes aside, together with new files. Ignored files stay where they are.",
    changes:
      "Your files go back to the last commit. The changes wait in the stash on this computer. Your branch and the server stay the same.",
    undo: "Use Restore stash.",
    risk: "changes",
  },
  stashPop: {
    title: "Restore stash",
    what: "Brings back the newest stash and removes it from the stash list. If it clashes with your files, Git keeps the stash and may leave conflicts to resolve.",
    changes:
      "Your files get the stashed changes. Edits that were staged may need staging again. Your branch and the server stay the same.",
    undo: "Use Stash again. It puts aside all uncommitted changes, also the ones you made in the meantime.",
    risk: "changes",
  },
  abortMerge: {
    title: "Abort merge",
    what: "Stops a merge that is waiting for you to resolve conflicts and tries to restore the state from before it.",
    changes:
      "Your files go back to how they were before the merge. Conflicts you already resolved are lost. Changes you had not committed before the merge may be lost too. The server stays the same.",
    undo: "There is no undo. You can start the merge again and resolve the conflicts from the beginning.",
    risk: "danger",
  },
  undoCommit: {
    title: "Undo last commit",
    what: "Removes the last commit from your branch and keeps its changes staged.",
    changes:
      "Your branch goes back by one commit. Your files stay the same. The server stays the same.",
    undo: "Commit again. To get the very same commit back, type git reset --soft ORIG_HEAD right away.",
    risk: "danger",
  },
  revert: {
    title: "Revert commit",
    what: "Makes a new commit that does the opposite of the selected one. The old commit stays in the history. Git may stop on conflicts.",
    changes:
      "Your branch gets one new commit and your files lose the changes of the selected one. The server gets nothing until you push.",
    undo: "Revert the new commit too. If Git stopped on conflicts, type git revert --abort.",
    risk: "changes",
  },
  discard: {
    title: "Discard changes",
    what: "Throws away the changes in the selected files that are not staged.",
    changes:
      "The files go back to their staged version, or to the last commit if nothing in them is staged. Your branch and the server stay the same.",
    undo: "There is no undo. Discarded changes cannot be recovered.",
    risk: "danger",
  },
};

export const gitLesson = (action: GitAction): GitLesson => LESSONS[action];
