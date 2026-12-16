import type { AgentProfile, Provider } from "$lib/types";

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
