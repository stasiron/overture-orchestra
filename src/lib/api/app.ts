import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

/** Mirrors `AppInfo` in `src-tauri/src/app_info.rs`. */
export interface AppInfo {
  version: string;
  /** Time of the last installation (Unix ms). */
  updatedMs: number | null;
}

export const appInfo = () => invoke<AppInfo>("app_info");

/** The programs from `names` that are not on this computer. */
export const programsMissing = (names: string[]) =>
  invoke<string[]>("programs_missing", { names });

/** Whether Claude Code has the ponytail plugin. */
export const ponytailInstalled = () => invoke<boolean>("ponytail_installed");

/** `force` = the user confirmed stopping running sessions. */
export const appQuit = (force: boolean) => invoke<void>("app_quit", { force });

/** Tray "Quit" while sessions run: the main window must ask the user. */
export const onConfirmQuit = (
  cb: (running: number) => void,
): Promise<UnlistenFn> =>
  listen<{ running: number }>("confirm-quit", (e) => cb(e.payload.running));
