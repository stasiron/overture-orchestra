/**
 * Commands for the skills CLI (`npx skills`) and the agents' plugin installers. The result is typed
 * into a PowerShell terminal, so every value must pass a strict allow-list and is single-quoted.
 * Never adds `-y`: the CLI has to ask the human and show its security audit.
 */
import type { Provider } from "$lib/types";

/** One entry of `src-tauri/resources/agent-plugins.json`. */
export interface AgentPlugin {
  id: string;
  /** Installed skill name used to detect this plugin; omit when unknown. */
  skill?: string;
  name: string;
  description: string;
  homepage: string;
  install: { claude?: string; antigravity?: string };
  /** Works in the whole session at one of `levels`; `skill` sets the level by hand. */
  modes?: { env: string; levels: string[]; default: string; skill: string };
  /** Built-in default state in 2O sessions; omit = 2O sets nothing. */
  defaultState?: "on" | "off";
  notes: string;
}

export type SkillCommand =
  { ok: true; command: string } | { ok: false; error: string };

export type PluginCommands =
  | { ok: true; commands: { provider: Provider; command: string }[] }
  | { ok: false; error: string };

export const BAD_SOURCE =
  "Enter owner/repo or an https:// address without spaces or shell characters";
export const BAD_NAME = "This skill name cannot be used in a command";
export const BAD_PATH = "This folder path cannot be used in a command";
export const NO_PROVIDER = "No turned-on provider can take this skill";
export const BAD_PLUGIN = "This plugin has an install command 2O will not run";

/** Names the skills CLI uses for each provider (`-a`). */
const CLI_AGENTS: [Provider, string][] = [
  ["claude", "claude-code"],
  ["antigravity", "antigravity-cli"],
  ["codex", "codex"],
];

/** `owner/repo`, optionally `@` followed by a tag, commit or skill name. */
const REPO =
  /^[A-Za-z0-9][A-Za-z0-9-]*\/(?!\.{1,2}(?:@|$))[A-Za-z0-9._-]+(?:@[A-Za-z0-9][A-Za-z0-9._/-]*)?$/;
/** No `&` or `%`: `npx.cmd` would hand them to cmd.exe. */
const URL_SOURCE =
  /^https:\/\/[A-Za-z0-9][A-Za-z0-9.-]*(?::\d+)?(?:\/[A-Za-z0-9._~/@+=?#-]*)?$/;
const SKILL_NAME = /^[\p{L}\p{N}_][\p{L}\p{M}\p{N} _.:-]*$/u;
/** Absolute folder. The allow-list also keeps out the curly quotes PowerShell treats as `'`. */
const FOLDER = /^(?:[A-Za-z]:[\\/]|\/)[\p{L}\p{M}\p{N} _.()[\]{}+@#~\\/-]*$/u;

/** Plugin commands are built in, yet only these two exact shapes are ever run. */
const PLUGIN_SHAPES = {
  claude:
    /^claude plugin install [a-z0-9][a-z0-9-]* --marketplace [A-Za-z0-9][A-Za-z0-9-]*\/[A-Za-z0-9._-]+$/,
  antigravity: /^agy plugin install https:\/\/github\.com\/[A-Za-z0-9._/-]+$/,
};

function add(source: string, providers: Provider[]): SkillCommand {
  const agents = CLI_AGENTS.filter(([p]) => providers.includes(p));
  // Without `-a` the CLI would offer every agent, the one we copy from included.
  if (agents.length === 0) return { ok: false, error: NO_PROVIDER };
  const flags = agents.map(([, agent]) => `-a ${agent}`).join(" ");
  return { ok: true, command: `npx skills add '${source}' -g ${flags}` };
}

/** Installs from a GitHub repo or an https address typed by the human. */
export function installCommand(
  source: string,
  providers: Provider[],
): SkillCommand {
  const value = source.trim();
  if (!REPO.test(value) && !URL_SOURCE.test(value)) {
    return { ok: false, error: BAD_SOURCE };
  }
  return add(value, providers);
}

/** Copies a listed skill folder. `missing` holds only the providers without the skill. */
export function copyToAllCommand(
  path: string,
  missing: Provider[],
): SkillCommand {
  // A trailing `\` would escape the closing quote Windows PowerShell adds.
  const folder = path.replace(/[\\/]+$/, "");
  if (!FOLDER.test(folder)) return { ok: false, error: BAD_PATH };
  return add(folder, missing);
}

function byName(verb: "update" | "remove", name: string): SkillCommand {
  if (!SKILL_NAME.test(name)) return { ok: false, error: BAD_NAME };
  return { ok: true, command: `npx skills ${verb} '${name}' -g` };
}

export const updateCommand = (name: string) => byName("update", name);

export const removeCommand = (name: string) => byName("remove", name);

/** The plugin's install command for each of `providers` that it supports. */
export function pluginCommands(
  plugin: AgentPlugin,
  providers: Provider[],
): PluginCommands {
  const commands: { provider: Provider; command: string }[] = [];
  for (const provider of ["claude", "antigravity"] as const) {
    const command = plugin.install[provider];
    if (command === undefined || !providers.includes(provider)) continue;
    if (!PLUGIN_SHAPES[provider].test(command)) {
      return { ok: false, error: BAD_PLUGIN };
    }
    commands.push({ provider, command });
  }
  return { ok: true, commands };
}
