import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

/** true = terminals in their own window, false = back in the main window. */
export const terminalsWindowSet = (detached: boolean) =>
  invoke<void>("terminals_window_set", { detached });

export const onTerminalsDetached = (
  cb: (detached: boolean) => void,
): Promise<UnlistenFn> =>
  listen<{ detached: boolean }>("terminals-detached", (e) =>
    cb(e.payload.detached),
  );
