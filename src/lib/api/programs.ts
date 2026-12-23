import { invoke } from "@tauri-apps/api/core";
import type { ProgramUpdate } from "$lib/logic/programs";

/** The programs from `names` that are not on this computer. */
export const programsMissing = (names: string[]) =>
  invoke<string[]>("programs_missing", { names });

/** Newer versions winget has for the packages `ids`. */
export const programsUpdates = (ids: string[]) =>
  invoke<ProgramUpdate[]>("programs_updates", { ids });

/** Claude Code plugins, as `<plugin>@<marketplace>`. */
export const pluginsInstalled = () => invoke<string[]>("plugins_installed");
