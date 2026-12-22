/** Pure helpers for the Recommended section on the Skills screen. */
import type { Provider } from "$lib/types";
import type { SkillInfo } from "$lib/types-skills";
import type { AgentPlugin } from "./skillCommands";

const FIRST_PLUGIN_ID = "understand-anything";

/** Puts Understand Anything first while preserving the order of the rest. */
export function sortRecommended(plugins: AgentPlugin[]): AgentPlugin[] {
  return [...plugins].sort((a, b) => {
    if (a.id === FIRST_PLUGIN_ID && b.id !== FIRST_PLUGIN_ID) return -1;
    if (b.id === FIRST_PLUGIN_ID && a.id !== FIRST_PLUGIN_ID) return 1;
    return 0;
  });
}

/**
 * Finds the installed skill matching `plugin.skill`.
 * Returns `undefined` when the plugin has no `skill` field instead of guessing.
 */
export function findPluginSkill(
  plugin: AgentPlugin,
  skills: SkillInfo[],
): SkillInfo | undefined {
  const target = plugin.skill?.trim().toLowerCase();
  if (!target) return undefined;
  return skills.find((s) => s.name.toLowerCase() === target);
}

/** True only when `plugin.skill` is known and present in `skills`. */
export function isPluginInstalled(
  plugin: AgentPlugin,
  skills: SkillInfo[],
): boolean {
  return findPluginSkill(plugin, skills) !== undefined;
}

/** Filters out install commands for providers that already have the skill. */
export function missingPluginCommands(
  commands: { provider: Provider; command: string }[],
  installed?: SkillInfo,
): { provider: Provider; command: string }[] {
  if (!installed) return commands;
  return commands.filter((c) => !installed.providers.includes(c.provider));
}
