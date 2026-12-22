import type {
  AgentProfile,
  AppConfig,
  ConversationMode,
  Provider,
} from "$lib/types";
import { activeDefault, activeEfforts } from "./agentSwitches";

export { activeDefault, activeEfforts, toggleEffort } from "./agentSwitches";

export const SWITCHABLE_PROVIDERS: { id: Provider; label: string }[] = [
  { id: "claude", label: "Claude" },
  { id: "antigravity", label: "Antigravity" },
  { id: "codex", label: "Codex" },
];

const PROVIDER_NAMES: Record<Provider, string> = {
  claude: "Claude Code",
  antigravity: "Antigravity",
  codex: "Codex",
  custom: "Custom",
};

/** True unless the provider is explicitly turned off in Settings. */
export function providerEnabled(
  cfg: Pick<AppConfig, "disabledProviders"> | null | undefined,
  provider: Provider,
): boolean {
  return !(cfg?.disabledProviders ?? []).includes(provider);
}

/** Agents that are switched on and whose provider is not turned off in Settings. */
export function enabledAgents(
  cfg: Pick<AppConfig, "agents" | "disabledProviders"> | null | undefined,
): AgentProfile[] {
  if (!cfg) return [];
  return cfg.agents.filter(
    (a) => a.enabled && providerEnabled(cfg, a.provider),
  );
}

/** Return a new disabledProviders list with `provider` turned on or off. */
export function toggleProvider(
  disabled: Provider[],
  provider: Provider,
  enabled: boolean,
): Provider[] {
  const rest = disabled.filter((p) => p !== provider);
  return enabled ? rest : [...rest, provider];
}

/** Pick the preset agent if it is enabled (or explicit null = shell), else first enabled. */
export function pickInitialAgent(
  agents: AgentProfile[],
  preset: string | null | undefined,
): string | null {
  if (preset === null) return null;
  if (preset && agents.some((a) => a.id === preset)) return preset;
  return agents[0]?.id ?? null;
}

function flagValue(args: string[], flag: string): string | null {
  const i = args.indexOf(flag);
  const v = i >= 0 ? args[i + 1] : undefined;
  return v && !v.startsWith("-") && !v.includes("{") ? v : null;
}

/** "Claude Code · opus · high": program, model and level (the given one or the default). */
export function agentSubtitle(a: AgentProfile, effort?: string | null): string {
  return [
    PROVIDER_NAMES[a.provider],
    a.model ?? flagValue(a.args, "--model"),
    effort ?? activeDefault(a) ?? flagValue(a.args, "--effort"),
  ]
    .filter(Boolean)
    .join(" · ");
}

/** "low, medium high" → ["low", "medium", "high"] (no duplicates). */
export function parseLevels(line: string): string[] {
  return [...new Set(line.split(/[\s,]+/).filter(Boolean))];
}

/** The chosen active level if available, else the active default (null = no levels). */
export function effortFor(
  a: AgentProfile | null,
  chosen: string | null,
): string | null {
  const active = a ? activeEfforts(a) : [];
  if (active.length === 0) return null;
  return chosen && active.includes(chosen) ? chosen : activeDefault(a!);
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
