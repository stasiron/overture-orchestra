import type { EffectiveSkill, SkillChoice } from "$lib/types-skills";
import { currentValue, ownValue, withValue } from "./skillRules";

export interface StepSkillList {
  stepId: number;
  items: EffectiveSkill[];
  choice: SkillChoice;
}

export interface MergedWaveSkills {
  items: EffectiveSkill[];
  choice: SkillChoice;
  mixed: Set<string>;
  currentLabels: Record<string, string>;
  notes: Record<string, string>;
}

export interface SaveGroup {
  steps: number[];
  choice: SkillChoice | null;
}

const formatSteps = (ids: number[]) =>
  ids.length === 1
    ? `Applies to step #${ids[0]}`
    : `Applies to steps #${ids.join(", #")}`;

/** Merge effective lists and board choices of several steps, marking differences as Mixed. */
export function mergeWaveSkills(entries: StepSkillList[]): MergedWaveSkills {
  const byId = new Map<
    string,
    {
      item: EffectiveSkill;
      stepIds: number[];
      choices: string[];
      now: string[];
    }
  >();
  for (const entry of entries) {
    for (const item of entry.items) {
      const slot = byId.get(item.id) ?? {
        item: { ...item, providers: [...item.providers] },
        stepIds: [],
        choices: [],
        now: [],
      };
      slot.stepIds.push(entry.stepId);
      slot.choices.push(ownValue(item, entry.choice));
      slot.now.push(currentValue(item));
      if (!item.enforced) slot.item.enforced = false;
      if (slot.item.levels.length === 0 && item.levels.length > 0) {
        slot.item.levels = [...item.levels];
      }
      for (const p of item.providers) {
        if (!slot.item.providers.includes(p)) slot.item.providers.push(p);
      }
      byId.set(item.id, slot);
    }
  }
  const items: EffectiveSkill[] = [];
  let choice: SkillChoice = { states: {}, modes: {} };
  const mixed = new Set<string>();
  const currentLabels: Record<string, string> = {};
  const notes: Record<string, string> = {};
  const sorted = [...byId.values()].sort((a, b) =>
    a.item.id.localeCompare(b.item.id),
  );
  for (const { item, stepIds, choices, now } of sorted) {
    items.push(item);
    const sameChoice = choices.every((c) => c === choices[0]);
    const sameNow = now.every((n) => n === now[0]);
    if (sameChoice) choice = withValue(choice, item, choices[0]);
    if (!sameChoice || !sameNow) mixed.add(item.id);
    if (!sameNow) currentLabels[item.id] = "Mixed";
    if (entries.length > 1 && stepIds.length < entries.length) {
      notes[item.id] = formatSteps(stepIds);
    }
  }
  return { items, choice, mixed, currentLabels, notes };
}

const normalize = (c: SkillChoice): SkillChoice | null => {
  const sort = <T>(r: Record<string, T>) =>
    Object.fromEntries(
      Object.entries(r).sort(([a], [b]) => a.localeCompare(b)),
    );
  const states = sort(c.states);
  const modes = sort(c.modes);
  if (Object.keys(states).length === 0 && Object.keys(modes).length === 0) {
    return null;
  }
  return { states, modes };
};

/** Apply only `dirty` item ids from `draft` to each step, preserving its other choices. */
export function planWaveSaves(
  entries: StepSkillList[],
  draft: SkillChoice,
  dirty: ReadonlySet<string>,
): SaveGroup[] {
  const groups = new Map<string, SaveGroup>();
  for (const entry of entries) {
    const owned = new Set(entry.items.map((i) => i.id));
    const next: SkillChoice = {
      states: { ...entry.choice.states },
      modes: { ...entry.choice.modes },
    };
    for (const id of dirty) {
      if (!owned.has(id)) continue;
      // Copied as it is: a plugin switched off is not the same as its level "off".
      delete next.states[id];
      delete next.modes[id];
      if (draft.states[id]) next.states[id] = draft.states[id];
      if (draft.modes[id]) next.modes[id] = draft.modes[id];
    }
    const choice = normalize(next);
    const key = JSON.stringify(choice);
    const group = groups.get(key) ?? { steps: [], choice };
    group.steps.push(entry.stepId);
    groups.set(key, group);
  }
  return [...groups.values()];
}
