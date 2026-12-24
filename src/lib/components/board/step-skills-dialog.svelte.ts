import { turnOff } from "$lib/logic/skillRules";
import {
  EMPTY_CHOICE,
  mergeWaveSkills,
  planWaveSaves,
  type StepSkillList,
} from "$lib/logic/stepSkills";
import { stepSkillsStore } from "$lib/stores/stepSkills.svelte";
import type { PlanStep } from "$lib/types";
import type { EffectiveSkill, SkillChoice } from "$lib/types-skills";

export interface StepSkillsTarget {
  kind: "step" | "wave";
  projectId: string;
  planId: string;
  /** 1-based wave number when `kind === "wave"`. */
  wave?: number;
  steps: PlanStep[];
}

const msg = (e: unknown) => (e instanceof Error ? e.message : String(e));

/** Open state, editing draft and focus-return handle for `StepSkillsDialog`. */
class StepSkillsDialogState {
  target = $state<StepSkillsTarget | null>(null);
  items = $state<EffectiveSkill[]>([]);
  draft = $state<SkillChoice>(EMPTY_CHOICE);
  mixed = $state<Set<string>>(new Set());
  currentLabels = $state<Record<string, string>>({});
  notes = $state<Record<string, string>>({});
  loading = $state(false);
  busy = $state(false);
  error = $state<string | null>(null);
  private entries: StepSkillList[] = [];
  private dirty = new Set<string>();
  private opener: HTMLElement | null = null;
  private seq = 0;

  openStep(
    projectId: string,
    planId: string,
    step: PlanStep,
    opener: HTMLElement | null,
  ) {
    this.open({ kind: "step", projectId, planId, steps: [step] }, opener);
  }

  openWave(
    projectId: string,
    planId: string,
    wave: number,
    steps: PlanStep[],
    opener: HTMLElement | null,
  ) {
    if (steps.length === 0) return;
    this.open({ kind: "wave", projectId, planId, wave, steps }, opener);
  }

  private async open(target: StepSkillsTarget, opener: HTMLElement | null) {
    const id = ++this.seq;
    Object.assign(this, { opener, target, loading: true, busy: false });
    this.error = null;
    this.dirty = new Set();
    try {
      const { projectId, planId, steps } = target;
      const ids = steps.map((s) => s.id);
      const rows = await stepSkillsStore.loadEntries(projectId, planId, ids);
      if (id !== this.seq) return;
      const m = mergeWaveSkills(rows);
      this.entries = rows;
      this.items = m.items;
      this.draft = m.choice;
      this.mixed = m.mixed;
      this.currentLabels = m.currentLabels;
      this.notes = m.notes;
    } catch (e) {
      if (id !== this.seq) return;
      this.entries = [];
      this.items = [];
      this.error = msg(e);
    } finally {
      if (id === this.seq) this.loading = false;
    }
  }

  change(next: SkillChoice, changedIds: string[] = []) {
    this.draft = next;
    const mixed = new Set(this.mixed);
    for (const id of changedIds) {
      this.dirty.add(id);
      mixed.delete(id);
    }
    this.mixed = mixed;
  }

  plainAgent() {
    this.draft = turnOff(this.draft, this.items);
    this.dirty = new Set(this.items.map((i) => i.id));
    this.mixed = new Set();
  }

  private async run(fn: (t: StepSkillsTarget) => Promise<void>) {
    const t = this.target;
    if (!t) return;
    this.busy = true;
    this.error = null;
    try {
      await fn(t);
      this.close();
    } catch (e) {
      this.error = msg(e);
    } finally {
      this.busy = false;
    }
  }

  save() {
    if (this.dirty.size === 0) return this.close();
    const groups = planWaveSaves(
      this.entries,
      this.items,
      this.draft,
      this.dirty,
    );
    return this.run((t) =>
      stepSkillsStore.saveGroups(t.projectId, t.planId, groups),
    );
  }

  resetToPlan() {
    return this.run((t) =>
      stepSkillsStore.reset(
        t.projectId,
        t.planId,
        t.steps.map((s) => s.id),
      ),
    );
  }

  close() {
    this.seq++;
    this.target = null;
    const el = this.opener;
    this.opener = null;
    if (el) queueMicrotask(() => el.focus());
  }
}

export const stepSkillsDialog = new StepSkillsDialogState();
