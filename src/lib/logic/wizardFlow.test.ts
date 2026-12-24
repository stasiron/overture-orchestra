import { describe, expect, it } from "vitest";
import type { Wizard } from "$lib/types-learning";
import data from "../../../learning-pack/wizard.json";
import { sentence } from "./promptWizard";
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
} from "./wizardFlow";

const wizard: Wizard = data;

describe("wizard flow", () => {
  it("suggests a kind from text and walks forward and back", () => {
    let flow = startFlow(wizard, "zrób sklep");
    expect(flow.phase).toEqual({ name: "kind" });
    expect(flow.kindId).toBe("shop");
    expect(currentKind(flow, wizard)?.id).toBe("shop");
    expect(flow.ruleIds).toEqual(
      wizard.rules.filter((r) => r.on).map((r) => r.id),
    );
    expect(flow.askFirst).toBe(wizard.askFirst.on);

    flow = nextStep(flow, wizard);
    expect(flow.phase).toEqual({ name: "question", index: 0 });
    flow = answerQuestion(flow, "shop-goods", "świece");
    flow = nextStep(flow, wizard);
    expect(flow.phase).toEqual({ name: "question", index: 1 });
    flow = prevStep(flow, wizard);
    expect(flow.phase).toEqual({ name: "question", index: 0 });
    expect(flow.answers["shop-goods"]).toBe("świece");
    flow = prevStep(flow, wizard);
    expect(flow.phase).toEqual({ name: "kind" });
    // Cannot go back before the first step.
    expect(prevStep(flow, wizard)).toEqual(flow);
  });

  it("blocks advancing without a kind and supports empty answers", () => {
    let flow = startFlow(wizard, "cześć");
    expect(flow.kindId).toBeNull();
    expect(nextStep(flow, wizard).phase).toEqual({ name: "kind" });

    flow = chooseKind(flow, "change");
    flow = nextStep(flow, wizard);
    flow = answerQuestion(flow, "change-place", "   ");
    expect("change-place" in flow.answers).toBe(false);

    flow = answerQuestion(flow, "change-place", null);
    expect(flow.answers["change-place"]).toBeNull();
    flow = nextStep(flow, wizard);
    flow = nextStep(flow, wizard);
    flow = nextStep(flow, wizard);
    expect(flow.phase).toEqual({ name: "result" });
    // Going back from result lands on the last question.
    expect(prevStep(flow, wizard).phase).toEqual({
      name: "question",
      index: 2,
    });
    // Advancing past result stays on result.
    expect(nextStep(flow, wizard).phase).toEqual({ name: "result" });
  });

  it("clears answers when changing kind and keeps them for the same kind", () => {
    let flow = startFlow(wizard, "zrób sklep");
    flow = answerQuestion(flow, "shop-currency", "euro (EUR)");
    flow = setEdited(flow, "ręczny tekst");

    expect(chooseKind(flow, "shop")).toBe(flow);

    flow = chooseKind(flow, "fix");
    expect(flow.kindId).toBe("fix");
    expect(flow.answers).toEqual({});
    expect(flow.edited).toBeNull();
  });

  it("skips questions for a kind without any", () => {
    const emptyKindWizard: Wizard = {
      ...wizard,
      kinds: [{ id: "empty", label: "Puste", match: [], questions: [] }],
    };
    let flow = chooseKind(startFlow(emptyKindWizard, ""), "empty");
    flow = nextStep(flow, emptyKindWizard);
    expect(flow.phase).toEqual({ name: "result" });
    flow = prevStep(flow, emptyKindWizard);
    expect(flow.phase).toEqual({ name: "kind" });
  });

  it("keeps manual edits when toggling rules or askFirst", () => {
    let flow = setEdited(startFlow(wizard, "zrób sklep"), "własny tekst.");
    const { id, text } = wizard.rules[0];
    flow = toggleRule(flow, wizard, id);
    expect(flow.ruleIds).not.toContain(id);
    expect(flow.edited).toBe("własny tekst.");

    flow = toggleRule(flow, wizard, id);
    expect(flow.ruleIds).toContain(id);
    expect(flow.edited).toBe(`własny tekst. ${sentence(text)}`);
    flow = toggleRule(flow, wizard, id);
    expect(flow.edited).toBe("własny tekst.");

    flow = toggleAskFirst(flow, wizard);
    expect(flow.askFirst).toBe(!wizard.askFirst.on);
    expect(flow.edited).toBe("własny tekst.");
    flow = toggleAskFirst(flow, wizard);
    expect(flow.edited).toContain(sentence(wizard.askFirst.text));

    // Without manual edits the prompt is built again.
    flow = toggleRule(startFlow(wizard, "zrób sklep"), wizard, id);
    expect(flow.edited).toBeNull();
  });
});
