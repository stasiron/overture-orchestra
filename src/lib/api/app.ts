import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

/** `force` = the user confirmed stopping running sessions. */
export const appQuit = (force: boolean) => invoke<void>("app_quit", { force });

/** Tray "Quit" while sessions run: the main window must ask the user. */
export const onConfirmQuit = (
  cb: (running: number) => void,
): Promise<UnlistenFn> =>
  listen<{ running: number }>("confirm-quit", (e) => cb(e.payload.running));
