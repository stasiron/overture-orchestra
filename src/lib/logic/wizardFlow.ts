// Step state for the prompt wizard window. Pure logic, no Svelte or Tauri.
import type { Kind, Wizard } from "$lib/types-learning";
import { detectKind, sentence, type Answers } from "./promptWizard";

export type WizardPhase =
  { name: "kind" } | { name: "question"; index: number } | { name: "result" };

export interface WizardFlow {
  phase: WizardPhase;
  kindId: string | null;
  answers: Answers;
  ruleIds: string[];
  askFirst: boolean;
  /** Manual edit on the result step; null = use the built prompt. */
  edited: string | null;
}

export function startFlow(wizard: Wizard, original: string): WizardFlow {
  return {
    phase: { name: "kind" },
    kindId: detectKind(original, wizard)?.id ?? null,
    answers: {},
    ruleIds: wizard.rules.filter((r) => r.on).map((r) => r.id),
    askFirst: wizard.askFirst.on,
    edited: null,
  };
}

export function currentKind(flow: WizardFlow, wizard: Wizard): Kind | null {
  return wizard.kinds.find((k) => k.id === flow.kindId) ?? null;
}

export function chooseKind(flow: WizardFlow, kindId: string): WizardFlow {
  if (kindId === flow.kindId) return flow;
  return { ...flow, kindId, answers: {}, edited: null };
}

export function answerQuestion(
  flow: WizardFlow,
  questionId: string,
  value: string | null,
): WizardFlow {
  const answers = { ...flow.answers };
  if (value === null) answers[questionId] = null;
  else if (value.trim() === "") delete answers[questionId];
  else answers[questionId] = value;
  return { ...flow, answers, edited: null };
}

export function nextStep(flow: WizardFlow, wizard: Wizard): WizardFlow {
  if (flow.phase.name === "kind") {
    const kind = currentKind(flow, wizard);
    if (!kind) return flow;
    return {
      ...flow,
      phase:
        kind.questions.length > 0
          ? { name: "question", index: 0 }
          : { name: "result" },
    };
  }
  if (flow.phase.name === "question") {
    const kind = currentKind(flow, wizard);
    if (!kind) return { ...flow, phase: { name: "kind" } };
    const next = flow.phase.index + 1;
    return {
      ...flow,
      phase:
        next < kind.questions.length
          ? { name: "question", index: next }
          : { name: "result" },
    };
  }
  return flow;
}

export function prevStep(flow: WizardFlow, wizard: Wizard): WizardFlow {
  if (flow.phase.name === "question") {
    const prev = flow.phase.index - 1;
    return {
      ...flow,
      phase: prev >= 0 ? { name: "question", index: prev } : { name: "kind" },
    };
  }
  if (flow.phase.name === "result") {
    const kind = currentKind(flow, wizard);
    if (!kind || kind.questions.length === 0) {
      return { ...flow, phase: { name: "kind" } };
    }
    return {
      ...flow,
      phase: { name: "question", index: kind.questions.length - 1 },
    };
  }
  return flow;
}

/** Text edited by hand stays: only this one sentence is added or taken out. */
function patch(edited: string | null, text: string, on: boolean) {
  if (edited === null) return null;
  const line = sentence(text);
  if (!on) return edited.replace(line, () => "").trim();
  return edited.includes(line) ? edited : `${edited.trimEnd()} ${line}`;
}

export function toggleRule(
  flow: WizardFlow,
  wizard: Wizard,
  ruleId: string,
): WizardFlow {
  const on = !flow.ruleIds.includes(ruleId);
  const ruleIds = on
    ? [...flow.ruleIds, ruleId]
    : flow.ruleIds.filter((id) => id !== ruleId);
  const text = wizard.rules.find((r) => r.id === ruleId)?.text ?? "";
  return { ...flow, ruleIds, edited: patch(flow.edited, text, on) };
}

export function toggleAskFirst(flow: WizardFlow, wizard: Wizard): WizardFlow {
  const askFirst = !flow.askFirst;
  const edited = patch(flow.edited, wizard.askFirst.text, askFirst);
  return { ...flow, askFirst, edited };
}

export function setEdited(flow: WizardFlow, text: string): WizardFlow {
  return { ...flow, edited: text };
}
