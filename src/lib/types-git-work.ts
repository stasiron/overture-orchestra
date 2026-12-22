// Mirrors of src-tauri/src/git/status.rs.
export interface ChangedFile {
  /** From the repository's root; a new folder ends with "/". */
  path: string;
  oldPath: string | null;
  /** Git's status letter (M, A, D, R…) of what is added to the next commit. */
  staged: string | null;
  /** The letter of what is changed but not added. */
  unstaged: string | null;
  untracked: boolean;
  /** Both letters are null then. */
  conflicted: boolean;
}

export interface WorkStatus {
  /** null = detached HEAD. */
  branch: string | null;
  upstream: string | null;
  ahead: number;
  behind: number;
  files: ChangedFile[];
  merging: boolean;
  stashes: number;
  headIsMerge: boolean;
  headHasParent: boolean;
  remotes: string[];
}
