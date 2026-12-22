// Mirrors of src-tauri/src/git/remote.rs and file_diff.rs.
import type { CommitInfo } from "./types-git";

export interface RemoteBranch {
  /** Full name (`refs/remotes/origin/x`); pass this one to the git commands. */
  refName: string;
  remote: string;
  /** Name on the server (`x`). */
  name: string;
  head: string;
  lastCommit: CommitInfo;
  /** The local branch that tracks it, else the one with the same name. */
  local: string | null;
  aheadBase: number;
  behindBase: number;
  merged: boolean;
}

export interface RemoteOverview {
  /** Full ref of the server's default branch. */
  base: string | null;
  /** Newest first. */
  branches: RemoteBranch[];
  lastFetchMs: number | null;
}

export interface FileDiff {
  text: string;
  truncated: boolean;
}
