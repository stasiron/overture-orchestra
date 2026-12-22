import { notify } from "$lib/api/notify";
import { notificationText, shouldNotify } from "$lib/logic/notify";
import { configStore } from "$lib/stores/config.svelte";
import type { SessionInfo } from "$lib/types";

/** System notification when a session starts waiting or ends. */
export function noticeSession(
  prev: SessionInfo | undefined,
  next: SessionInfo,
) {
  const kind = shouldNotify(prev?.status, next.status);
  if (!kind) return;
  const name =
    configStore.config?.projects.find((p) => p.id === next.projectId)?.name ??
    "2O";
  notify(notificationText(kind, name, next.title)).catch(() => {});
}
