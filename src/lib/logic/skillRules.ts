import type {
  EffectiveSkill,
  SkillChoice,
  SkillRule,
  SkillSource,
} from "$lib/types-skills";

const sameScope = (
  r: SkillRule,
  projectId: string | null,
  agentId: string | null,
) => r.projectId === projectId && r.agentId === agentId;

/** This scope's own entries, without what it inherits. */
export function scopeChoice(
  rules: SkillRule[],
  projectId: string | null,
  agentId: string | null,
): SkillChoice {
  const rule = rules.find((r) => sameScope(r, projectId, agentId));
  return { states: rule?.states ?? {}, modes: rule?.modes ?? {} };
}

/** Replace the scope's rule; an empty one is removed. */
export function setScopeChoice(
  rules: SkillRule[],
  projectId: string | null,
  agentId: string | null,
  choice: SkillChoice,
): SkillRule[] {
  const rest = rules.filter((r) => !sameScope(r, projectId, agentId));
  const empty =
    Object.keys(choice.states).length === 0 &&
    Object.keys(choice.modes).length === 0;
  return empty ? rest : [...rest, { projectId, agentId, ...choice }];
}

/** The value of a row's list: a level for plugins with levels, else "on"/"off". */
export function ownValue(item: EffectiveSkill, choice: SkillChoice): string {
  const state = choice.states[item.id];
  if (item.levels.length === 0) return state ?? "default";
  if (state === "off" && item.levels.includes("off")) return "off";
  return choice.modes[item.id] ?? "default";
}

/** A new choice with the row set to `value`; "default" removes its entry. */
export function withValue(
  choice: SkillChoice,
  item: EffectiveSkill,
  value: string,
): SkillChoice {
  const states = { ...choice.states };
  const modes = { ...choice.modes };
  delete states[item.id];
  delete modes[item.id];
  if (value !== "default") {
    if (item.levels.length > 0) modes[item.id] = value;
    else states[item.id] = value as "on" | "off";
  }
  return { states, modes };
}

/** Switch off every given item, plugins with levels too (their skills leave the list). */
export function turnOff(
  choice: SkillChoice,
  items: EffectiveSkill[],
): SkillChoice {
  const states = { ...choice.states };
  const modes = { ...choice.modes };
  for (const item of items) {
    states[item.id] = "off";
    delete modes[item.id];
  }
  return { states, modes };
}

export function filterByName(
  items: EffectiveSkill[],
  query: string,
): EffectiveSkill[] {
  const q = query.trim().toLowerCase();
  return q ? items.filter((i) => i.name.toLowerCase().includes(q)) : items;
}

/** Tokens every Claude session of the scope gets; null = no Claude item in it. */
export function sessionTokens(items: EffectiveSkill[]): number | null {
  // `enforced` is true only where Claude runs the session.
  const claude = items.filter((i) => i.enforced);
  if (claude.length === 0) return null;
  return claude
    .filter((i) => i.state !== "off")
    .reduce((sum, i) => sum + i.listTokens, 0);
}

const SOURCES: Record<SkillSource, string> = {
  default: "",
  all: "from All projects",
  model: "from this model",
  project: "from this project",
  projectModel: "from this project and model",
  plan: "from the plan",
  board: "from the board",
};

/** "ultra, from All projects": what a session of the scope gets now. */
export function currentValue(item: EffectiveSkill): string {
  const value = item.state === "off" ? "off" : (item.level ?? item.state);
  const builtIn = item.source === "default" && value !== "default";
  const source = builtIn ? "built-in default" : SOURCES[item.source];
  return [value, source].filter(Boolean).join(", ");
}
