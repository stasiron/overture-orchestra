import type { AppConfig } from "$lib/types";
import { enabledAgents } from "./agents";

/** Mirrors `ProgramUpdate` in `src-tauri/src/programs.rs`. */
export interface ProgramUpdate {
  id: string;
  version: string;
}

export interface Program {
  /** What 2O looks for on this computer. */
  command: string;
  name: string;
  /** Official winget package. */
  id: string;
  use: string;
  /** What only the human can do after installing. */
  next?: string;
}

/** Programs 2O can install. A new one needs only an entry here. */
export const PROGRAMS: Program[] = [
  {
    command: "git",
    name: "Git",
    id: "Git.Git",
    use: "Plans, branches and worktrees. 2O needs it.",
  },
  {
    command: "node",
    name: "Node.js",
    id: "OpenJS.NodeJS.LTS",
    use: "Installs skills (npx) and opens the code map.",
  },
  {
    command: "gh",
    name: "GitHub CLI",
    id: "GitHub.cli",
    use: "Pull requests, CI and deployments.",
    next: 'Sign in: run "gh auth login" in a terminal.',
  },
  {
    command: "claude",
    name: "Claude Code",
    id: "Anthropic.ClaudeCode",
    use: "Claude agents and their plugins.",
    next: 'Sign in: run "claude" in a terminal.',
  },
  {
    command: "agy",
    name: "Antigravity CLI",
    id: "Google.AntigravityCLI",
    use: "Antigravity agents.",
    next: 'Sign in: run "agy" in a terminal.',
  },
  {
    command: "codex",
    name: "Codex CLI",
    id: "OpenAI.Codex",
    use: "Codex agents that you add in Settings → Agents.",
    next: 'Sign in: run "codex" in a terminal.',
  },
  {
    command: "ollama",
    name: "Ollama",
    id: "Ollama.Ollama",
    use: "Local models for summaries and chat.",
    next: "Download a model in Settings → General → Local model.",
  },
];

export const installProgram = (p: Program) => `winget install --id ${p.id} -e`;
export const updateProgram = (id: string) => `winget upgrade --id ${id} -e`;

/** The programs the enabled agents start, each once. */
export function agentPrograms(
  cfg: Pick<AppConfig, "agents" | "disabledProviders"> | null,
): string[] {
  const commands = enabledAgents(cfg).map((a) => a.command);
  return [...new Set(commands.filter(Boolean))];
}

/** Programs 2O or an enabled agent cannot work without. */
export const neededPrograms = (cfg: Parameters<typeof agentPrograms>[0]) => [
  ...new Set(["git", "node", ...agentPrograms(cfg)]),
];

const PLUGIN_ID = /^[a-z0-9][a-z0-9-]*@[A-Za-z0-9][A-Za-z0-9._-]*$/;

/** The installed `<plugin>@<marketplace>` of a plugin 2O knows, if any. */
export const installedPlugin = (plugin: string, installed: string[]) =>
  installed.find((id) => id.startsWith(`${plugin}@`) && PLUGIN_ID.test(id));

export function updatePlugin(id: string): string {
  const marketplace = id.slice(id.indexOf("@") + 1);
  return `claude plugin marketplace update ${marketplace}; claude plugin update ${id}`;
}

const DAY_MS = 24 * 60 * 60 * 1000;

/** Whether the automatic update may run again; `last` is 0 before the first one. */
export const updateDue = (last: number, now: number) => now - last >= DAY_MS;

/** One line that updates everything 2O knows; "" when there is nothing to do. */
export function updateAll(
  updates: ProgramUpdate[],
  knownPlugins: string[],
  installed: string[],
): string {
  const plugins = knownPlugins.flatMap(
    (p) => installedPlugin(p, installed) ?? [],
  );
  return [
    ...updates.map((u) => updateProgram(u.id)),
    ...plugins.map(updatePlugin),
  ].join("; ");
}
