import * as api from "$lib/api/skills";
import {
  findStepChoice,
  hasStepChoice,
  stepSkillsKey,
  type SaveGroup,
} from "$lib/logic/stepSkills";
import type { Plan } from "$lib/types";
import type {
  EffectiveSkill,
  SkillChoice,
  StepSkills,
} from "$lib/types-skills";

/** Per-step skill overrides from `step-skills.json` and effective lists for the active plan. */
class StepSkillsStore {
  projectId = $state<string | null>(null);
  choices = $state<StepSkills[]>([]);
  effective = $state<Record<string, EffectiveSkill[]>>({});
  error = $state<string | null>(null);
  private planKey = "";

  async load(projectId: string) {
    const changed = projectId !== this.projectId;
    this.projectId = projectId;
    if (changed) {
      this.choices = [];
      this.effective = {};
      this.planKey = "";
    }
    try {
      const list = await api.stepSkillsList(projectId);
      if (this.projectId === projectId) this.choices = list;
      this.error = null;
    } catch (e) {
      this.error = e instanceof Error ? e.message : String(e);
    }
  }

  async loadPlan(projectId: string, plan: Plan, rulesKey: string) {
    const key = `${projectId}|${plan.id}|${plan.modifiedMs}|${rulesKey}`;
    if (key === this.planKey) return;
    this.planKey = key;
    const rows = await Promise.all(
      plan.steps.map(async (step) => {
        try {
          const items = await api.skillsEffective({
            projectId,
            planId: plan.id,
            step: step.id,
          });
          return [stepSkillsKey(projectId, plan.id, step.id), items] as const;
        } catch {
          return null;
        }
      }),
    );
    if (this.planKey !== key) return;
    const next = { ...this.effective };
    for (const row of rows) {
      if (row) next[row[0]] = row[1];
    }
    this.effective = next;
  }

  of(projectId: string, planId: string, step: number) {
    return this.effective[stepSkillsKey(projectId, planId, step)];
  }

  choiceOf(projectId: string, planId: string, step: number): SkillChoice {
    return findStepChoice(this.choices, projectId, planId, step);
  }

  loadEntries(projectId: string, planId: string, stepIds: number[]) {
    return Promise.all(
      stepIds.map(async (stepId) => ({
        stepId,
        items: await api.skillsEffective({ projectId, planId, step: stepId }),
        choice: this.choiceOf(projectId, planId, stepId),
      })),
    );
  }

  hasOverride(projectId: string, planId: string, step: number): boolean {
    return hasStepChoice(this.choices, projectId, planId, step);
  }

  async saveGroups(projectId: string, planId: string, groups: SaveGroup[]) {
    for (const group of groups) {
      await api.stepSkillsSave(projectId, planId, group.steps, group.choice);
    }
    await this.afterSave(
      projectId,
      planId,
      groups.flatMap((g) => g.steps),
    );
  }

  async reset(projectId: string, planId: string, steps: number[]) {
    await api.stepSkillsSave(projectId, planId, steps, null);
    await this.afterSave(projectId, planId, steps);
  }

  private async afterSave(projectId: string, planId: string, steps: number[]) {
    this.planKey = "";
    await this.load(projectId);
    const rows = await Promise.all(
      steps.map(async (step) => {
        try {
          const items = await api.skillsEffective({ projectId, planId, step });
          return [stepSkillsKey(projectId, planId, step), items] as const;
        } catch {
          return null;
        }
      }),
    );
    if (this.projectId !== projectId) return;
    const next = { ...this.effective };
    for (const row of rows) {
      if (row) next[row[0]] = row[1];
    }
    this.effective = next;
  }
}

export const stepSkillsStore = new StepSkillsStore();
