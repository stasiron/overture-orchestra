import { invoke } from "@tauri-apps/api/core";
import type { FileDiff, RemoteOverview } from "$lib/types-git-remote";

type Repo = { projectId: string; repo: string };

export const gitRemoteOverview = (r: Repo) =>
  invoke<RemoteOverview>("git_remote_overview", r);

/** Updates the server branches only; rejects instead of asking for a password. */
export const gitFetch = (r: Repo) => invoke<void>("git_fetch", r);

/** What `branch` changes in `path` since it left `base`. */
export const gitFileDiff = (
  r: Repo,
  branch: string,
  base: string,
  path: string,
) => invoke<FileDiff>("git_file_diff", { ...r, branch, base, path });
