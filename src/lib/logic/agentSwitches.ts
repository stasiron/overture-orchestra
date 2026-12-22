import type { AgentProfile } from "$lib/types";

/** Levels that are not switched off, in the profile's order. */
export const activeEfforts = (
  a: Pick<AgentProfile, "efforts" | "disabledEfforts">,
): string[] => a.efforts.filter((e) => !(a.disabledEfforts ?? []).includes(e));

/** The default level; when switched off, the nearest lower one, then a higher one. */
export function activeDefault(
  a: Pick<AgentProfile, "efforts" | "defaultEffort" | "disabledEfforts">,
): string | null {
  const at = a.defaultEffort ? a.efforts.indexOf(a.defaultEffort) : -1;
  if (at < 0) return null;
  const off = a.disabledEfforts ?? [];
  return (
    [...a.efforts.slice(0, at + 1).reverse(), ...a.efforts.slice(at + 1)].find(
      (e) => !off.includes(e),
    ) ?? null
  );
}

/** Toggle one level on/off; refuses to turn off the last enabled level. */
export function toggleEffort(
  efforts: string[],
  off: string[],
  level: string,
): string[] {
  if (off.includes(level)) return off.filter((e) => e !== level);
  return efforts.filter((e) => !off.includes(e)).length <= 1
    ? off
    : [...off, level];
}
