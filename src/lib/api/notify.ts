import {
  isPermissionGranted,
  requestPermission,
  sendNotification,
} from "@tauri-apps/plugin-notification";

let allowed: Promise<boolean> | null = null;

async function permission(): Promise<boolean> {
  if (await isPermissionGranted()) return true;
  return (await requestPermission()) === "granted";
}

/** System notification; silently skipped when the OS does not allow it. */
export async function notify(body: string) {
  allowed ??= permission().catch(() => false);
  if (await allowed) sendNotification({ title: "2O", body });
}
