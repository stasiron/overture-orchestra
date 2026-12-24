import type { PlanStep } from "$lib/types";
import type {
  EffectiveSkill,
  SkillChoice,
  StepSkills,
} from "$lib/types-skills";
import type { TaskState } from "./board";

export {
  mergeWaveSkills,
  planWaveSaves,
  type MergedWaveSkills,
  type SaveGroup,
  type StepSkillList,
} from "./stepSkillsWave";

export const EMPTY_CHOICE: SkillChoice = { states: {}, modes: {} };

export const stepSkillsKey = (
  projectId: string,
  planId: string,
  step: number,
) => `${projectId}|${planId}|${step}`;

export function disabledEditReason(state: TaskState): string | null {
  if (state === "done") return "This step is already done";
  if (state === "running" || state === "waiting") {
    return "Wait until this step stops running";
  }
  return null;
}

export const canEditStepSkills = (state: TaskState): boolean =>
  disabledEditReason(state) === null;

export const editableWaveSteps = (
  steps: PlanStep[],
  states: Record<number, TaskState>,
): PlanStep[] => steps.filter((s) => canEditStepSkills(states[s.id]));

const matches = (
  s: StepSkills,
  projectId: string,
  planId: string,
  step: number,
) => s.projectId === projectId && s.planId === planId && s.step === step;

export function findStepChoice(
  all: StepSkills[],
  projectId: string,
  planId: string,
  step: number,
): SkillChoice {
  const row = all.find((s) => matches(s, projectId, planId, step));
  return row
    ? { states: { ...row.states }, modes: { ...row.modes } }
    : EMPTY_CHOICE;
}

export const hasStepChoice = (
  all: StepSkills[],
  projectId: string,
  planId: string,
  step: number,
): boolean => all.some((s) => matches(s, projectId, planId, step));

export interface StepSkillsSummary {
  text: string;
  changed: boolean;
}

/** One-line card summary of what a step will actually get. */
export function stepSkillsSummary(
  items: EffectiveSkill[] | undefined,
  step: PlanStep,
  boardOverride: boolean,
): StepSkillsSummary {
  if (!items) {
    const parts = [
      ...Object.entries(step.modes).map(([k, v]) => `${k}: ${v}`),
      ...step.skills,
    ];
    return { text: parts.join(" · "), changed: boardOverride };
  }
  const changed = boardOverride || items.some((i) => i.source === "board");
  const label = (i: EffectiveSkill): string | null => {
    if (i.state === "off" || i.level === "off") return null;
    if (i.level) return `${i.name}: ${i.level}`;
    return i.state === "on" ? i.name : null;
  };
  const pick = (on: boolean) =>
    items
      .filter((i) => i.levels.length > 0 === on)
      .map(label)
      .filter((x): x is string => x !== null);
  const active = [...pick(true), ...pick(false)];
  if (active.length > 0) return { text: active.join(" · "), changed };
  const allOff =
    items.length > 0 &&
    items.every((i) => i.state === "off" || i.level === "off");
  return { text: allOff ? "No skills" : "Default", changed };
}
