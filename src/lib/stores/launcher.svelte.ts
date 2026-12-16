import type { ConversationMode } from "$lib/types";

export interface LauncherPreset {
  projectId?: string;
  /** undefined = keep the default agent; null = PowerShell. */
  agentId?: string | null;
  mode?: ConversationMode["mode"];
}

/** Open state of the "New terminal" launcher (button, Ctrl+T, quick start). */
class LauncherStore {
  preset = $state<LauncherPreset | null>(null);

  open(preset: LauncherPreset = {}) {
    this.preset = preset;
  }

  close() {
    this.preset = null;
  }
}

export const launcherStore = new LauncherStore();
