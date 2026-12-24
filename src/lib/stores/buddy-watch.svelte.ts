// Watches the app for the robot: the other stores and the human's activity. No timers.
import { untrack } from "svelte";
import { restorePending } from "$lib/api/restore";
import { gitEvents, sessionEvents, viewEvent } from "$lib/logic/learnEvents";
import type { GitSeen } from "$lib/logic/learnEvents";
import { configStore } from "$lib/stores/config.svelte";
import { gitWorkStore } from "$lib/stores/gitWork.svelte";
import { learningStore } from "$lib/stores/learning.svelte";
import { plansStore } from "$lib/stores/plans.svelte";
import { sessionsStore } from "$lib/stores/sessions.svelte";
import type { OpenSession, SessionInfo } from "$lib/types";
import type { LearnEvent } from "$lib/types-learning";

const MOVE_EVERY_MS = 1000;

export interface Activity {
  lastActiveMs: number;
  lastKeyMs: number;
}

export interface Watcher {
  emit(event: LearnEvent): void;
  sessions(list: SessionInfo[]): void;
}

/** Returns the cleanup. */
export function watchApp(seen: Activity, to: Watcher): () => void {
  const since = Date.now();
  seen.lastActiveMs = since; // the human has just opened 2O or switched the mode on
  let before: SessionInfo[] = [];
  let pending: OpenSession[] = [];
  let view = "";
  const git = new Map<string, GitSeen>();
  // Read before the human can click Restore, so reopened sessions are not "started".
  restorePending().then(
    (list) => (pending = list),
    () => {},
  );

  const moved = () => {
    const now = Date.now();
    if (now - seen.lastActiveMs >= MOVE_EVERY_MS) seen.lastActiveMs = now;
  };
  const typed = () => (seen.lastActiveMs = seen.lastKeyMs = Date.now());
  // capture: a terminal may stop the event before it reaches the window.
  const options = { passive: true, capture: true };
  window.addEventListener("pointermove", moved, options);
  window.addEventListener("keydown", typed, options);

  const stop = $effect.root(() => {
    $effect(() => {
      const list = sessionsStore.list;
      untrack(() => {
        const found = sessionEvents(before, list, since, pending);
        before = list;
        pending = found.pending;
        to.sessions(list);
        found.events.forEach((e) => to.emit(e));
      });
    });
    $effect(() => {
      const event = viewEvent(
        configStore.view,
        plansStore.view,
        configStore.selected,
      );
      const key = `${event?.name} ${event?.projectId}`;
      if (!event || key === view) return;
      // Waits for the pack, the progress and the mode, or the first view would be lost.
      if (!learningStore.progress || !learningStore.active(event.projectId))
        return;
      view = key;
      untrack(() => to.emit(event));
    });
    $effect(() => {
      const { status, projectId, repo } = gitWorkStore;
      // A mode switched off must not mark a warning as already seen.
      if (!status || !projectId || !learningStore.active(projectId)) return;
      untrack(() => {
        const key = `${projectId}|${repo}`;
        const found = gitEvents(git.get(key), status, projectId);
        git.set(key, found.seen);
        found.events.forEach((e) => to.emit(e));
      });
    });
  });

  return () => {
    stop();
    window.removeEventListener("pointermove", moved, options);
    window.removeEventListener("keydown", typed, options);
  };
}
