import {
  buildPrompt,
  cleanPrompt,
  needsHelp,
  reasons,
} from "$lib/logic/promptWizard";
import {
  answerQuestion,
  chooseKind,
  currentKind,
  nextStep,
  prevStep,
  setEdited,
  startFlow,
  toggleAskFirst,
  toggleRule,
  type WizardFlow,
} from "$lib/logic/wizardFlow";
import { buddyStore } from "$lib/stores/buddy.svelte";
import { configStore } from "$lib/stores/config.svelte";
import { learningStore } from "$lib/stores/learning.svelte";
import type { Wizard } from "$lib/types-learning";

export interface WizardRequest {
  original: string;
  projectId: string | null;
  anchor: string | null;
  /** A rejection keeps the wizard open and is shown there. */
  onuse: (text: string) => void | Promise<void>;
}

class PromptWizardDialog {
  request = $state<WizardRequest | null>(null);
  flow = $state<WizardFlow | null>(null);
  error = $state<string | null>(null);
  private using = false;

  get wizard(): Wizard | null {
    return learningStore.pack?.wizard ?? null;
  }

  get kind() {
    return this.flow && this.wizard
      ? currentKind(this.flow, this.wizard)
      : null;
  }

  get built() {
    if (!this.flow || !this.wizard || !this.kind || !this.request) return null;
    return buildPrompt(
      this.wizard,
      this.kind,
      this.request.original,
      this.flow.answers,
      this.flow.ruleIds,
      this.flow.askFirst,
    );
  }

  get finalText() {
    return this.flow?.edited ?? this.built?.text ?? "";
  }

  get tooLong() {
    return cleanPrompt(this.finalText).tooLong;
  }

  get missing() {
    return this.flow && this.kind ? reasons(this.kind, this.flow.answers) : [];
  }

  open(request: WizardRequest) {
    const w = this.wizard;
    this.request = request;
    this.error = null;
    this.flow = w ? startFlow(w, request.original) : null;
  }

  cancel() {
    this.request = null;
    this.flow = null;
  }

  use = async () => {
    const req = this.request;
    if (!req || this.using) return;
    this.using = true;
    this.error = null;
    try {
      // Cleaned again: a line break typed by hand would act as Enter in a terminal.
      await req.onuse(cleanPrompt(this.finalText).text);
    } catch (e) {
      this.error = String(e);
      return;
    } finally {
      this.using = false;
    }
    if (this.request === req) this.cancel();
    // Never include the prompt text in the event or learning log.
    buddyStore.emit({
      name: "prompt.improved",
      projectId: req.projectId,
      anchor: req.anchor,
    });
  };

  pickKind = (id: string) =>
    (this.flow = this.flow && chooseKind(this.flow, id));
  answer = (qId: string, val: string | null) =>
    (this.flow = this.flow && answerQuestion(this.flow, qId, val));
  next = () =>
    (this.flow =
      this.flow && this.wizard ? nextStep(this.flow, this.wizard) : this.flow);
  prev = () =>
    (this.flow =
      this.flow && this.wizard ? prevStep(this.flow, this.wizard) : this.flow);
  unknownAndNext = (qId: string) => {
    this.answer(qId, null);
    this.next();
  };
  edit = (text: string) =>
    (this.flow = this.flow && setEdited(this.flow, text));
  flipRule = (id: string) =>
    (this.flow =
      this.flow && this.wizard && toggleRule(this.flow, this.wizard, id));
  flipAskFirst = () =>
    (this.flow =
      this.flow && this.wizard && toggleAskFirst(this.flow, this.wizard));
}

export function shouldNudgePrompt(projectId: string, prompt: string): boolean {
  const muted = configStore.config?.learning.mutedTopics.includes("prompts");
  return (
    !muted &&
    !!learningStore.pack?.wizard &&
    learningStore.active(projectId) &&
    needsHelp(prompt)
  );
}

export async function mutePrompts() {
  const muted = configStore.config?.learning.mutedTopics ?? [];
  if (!muted.includes("prompts")) {
    await learningStore.saveConfig({ mutedTopics: [...muted, "prompts"] });
  }
}

export const promptWizard = new PromptWizardDialog();
