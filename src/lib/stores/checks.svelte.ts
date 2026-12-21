import * as api from "$lib/api/checks";
import type { CheckMark } from "$lib/types-checks";

function message(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}

/** Persistent manual-check marks loaded from `<app_local_data_dir>/checks.json`. */
class ChecksStore {
  marks = $state<Record<string, CheckMark>>({});
  loaded = $state(false);
  error = $state<string | null>(null);

  async load() {
    try {
      this.marks = await api.checksMarks();
      this.loaded = true;
      this.error = null;
    } catch (e) {
      this.error = message(e);
    }
  }

  async setMark(key: string, text: string, done: boolean, note: string) {
    const prev = this.marks[key];
    this.marks = {
      ...this.marks,
      [key]: { done, note, text, atMs: Date.now() },
    };
    try {
      await api.checksMark(key, text, done, note);
      this.error = null;
    } catch (e) {
      const next = { ...this.marks };
      if (prev) next[key] = prev;
      else delete next[key];
      this.marks = next;
      this.error = message(e);
    }
  }
}

export const checksStore = new ChecksStore();
