import type { ConversationMode } from "$lib/types";

export interface LauncherPreset {
  projectId?: string;
  /** undefined = keep the default agent; null = PowerShell. */
  agentId?: string | null;
  /** true = offer agents even when the project hides AI features (e.g. Map). */
  allowAgents?: boolean;
  /** true = hide local "Chat only" tiles (e.g. Map needs an agent). */
  agentsOnly?: boolean;
  mode?: ConversationMode["mode"];
  prompt?: string;
  note?: string;
  onStarted?: (external: boolean) => void;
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

  finish(external: boolean) {
    this.preset?.onStarted?.(external);
    this.preset = null;
  }
}

export const launcherStore = new LauncherStore();
