import type { AppConfig } from "$lib/types";
import { enabledAgents } from "./agents";
import { INSTALL_OLLAMA_COMMAND } from "./localModels";

/** Official winget packages of the programs 2O knows. */
export const INSTALL_COMMANDS: Record<string, string | undefined> = {
  claude: "winget install --id Anthropic.ClaudeCode -e",
  agy: "winget install --id Google.AntigravityCLI -e",
  codex: "winget install --id OpenAI.Codex -e",
  ollama: INSTALL_OLLAMA_COMMAND,
};

/** The programs the enabled agents start, each once. */
export function agentPrograms(
  cfg: Pick<AppConfig, "agents" | "disabledProviders"> | null,
): string[] {
  const commands = enabledAgents(cfg).map((a) => a.command);
  return [...new Set(commands.filter(Boolean))];
}
