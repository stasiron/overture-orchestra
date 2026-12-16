import { ask, open } from "@tauri-apps/plugin-dialog";

/** Native folder picker; null when the user cancels. */
export async function pickFolder(): Promise<string | null> {
  const path = await open({ directory: true, multiple: false });
  return typeof path === "string" ? path : null;
}

export const confirmWarning = (message: string, title: string) =>
  ask(message, { title, kind: "warning" });
