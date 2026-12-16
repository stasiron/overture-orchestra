import type { AgentProfile, ConversationMode, Provider } from "$lib/types";

const PROVIDER_NAMES: Record<Provider, string> = {
  claude: "Claude Code",
  antigravity: "Antigravity",
  codex: "Codex",
  custom: "Custom",
};

function flagValue(args: string[], flag: string): string | null {
  const i = args.indexOf(flag);
  const v = i >= 0 ? args[i + 1] : undefined;
  return v && !v.startsWith("-") && !v.includes("{") ? v : null;
}

/** "Claude Code · opus · high": program, then model and effort when the profile sets them. */
export function agentSubtitle(a: AgentProfile): string {
  const parts = [
    PROVIDER_NAMES[a.provider],
    flagValue(a.args, "--model"),
    flagValue(a.args, "--effort"),
  ];
  return parts.filter(Boolean).join(" · ");
}

/** Only Claude Code can show its own list of past conversations to pick from. */
export const canPickConversation = (p: Provider | null) => p === "claude";

/** Providers whose last conversation can be continued. */
export const canContinue = (p: Provider | null) =>
  p === "claude" || p === "antigravity";

export type ModeName = "new" | "continue" | "pick" | "resume";

/** Conversation choices the launcher offers for a provider (null = PowerShell). */
export function conversationModes(p: Provider | null): ModeName[] {
  if (p === "claude") return ["new", "continue", "pick", "resume"];
  if (p === "antigravity") return ["new", "continue"];
  return ["new"];
}

export const MODE_LABELS: Record<ModeName, string> = {
  new: "New",
  continue: "Continue last",
  pick: "Choose in agent…",
  resume: "From 2O history",
};

/** The launcher's choice as the backend's conversation mode (null = not ready). */
export function toConversation(
  mode: ModeName,
  resumeId: string | null,
): ConversationMode | null {
  if (mode !== "resume") return { mode };
  return resumeId ? { mode, id: resumeId } : null;
}
