import { describe, expect, it } from "vitest";
import type { Wizard } from "$lib/types-learning";
import data from "../../../learning-pack/wizard.json";
import {
  buildPrompt,
  cleanPrompt,
  detectKind,
  needsHelp,
  reasons,
} from "./promptWizard";

const wizard: Wizard = data;
const kind = (id: string) => wizard.kinds.find((k) => k.id === id)!;

describe("prompt wizard", () => {
  it("helps with a short request for a shop", () => {
    expect(needsHelp("zrób sklep")).toBe(true);
    expect(detectKind("zrób sklep", wizard)?.id).toBe("shop");
    expect(reasons(kind("shop"))).toHaveLength(4);
    const out = buildPrompt(wizard, kind("shop"), "zrób sklep", {
      "shop-currency": "złoty (PLN)",
    });
    expect(out.text).toContain("zrób sklep. Waluta: złoty (PLN). Nie używaj");
    expect(out.text.endsWith(wizard.askFirst.text)).toBe(true);
    expect(out.added.every((a) => a.text && a.why)).toBe(true);
    expect(out.tooLong).toBe(false);
  });

  it("does not repeat the rules when a result is improved again", () => {
    const first = buildPrompt(wizard, kind("shop"), "zrób sklep", {});
    const again = buildPrompt(wizard, kind("shop"), first.text, {
      "shop-currency": "euro (EUR)",
    });
    expect(again.added.map((a) => a.text)).toEqual(["Waluta: euro (EUR)."]);
    expect(again.text).toBe(`${first.text} Waluta: euro (EUR).`);
  });

  it("suggests the repair kind", () => {
    expect(needsHelp("napraw bo nie działa")).toBe(true);
    expect(detectKind("napraw bo nie działa", wizard)?.id).toBe("fix");
    for (const text of [
      "strona nie działa",
      "sklep się zepsuł",
      "aplikacja wywala błąd",
      "popraw błąd logowania",
    ])
      expect(detectKind(text, wizard)?.id).toBe("fix");
    expect(detectKind("zmień kolory w sklepie", wizard)?.id).toBe("change");
    expect(detectKind("cześć", wizard)).toBeNull();
  });

  it("leaves a good long prompt, an empty one and a command alone", () => {
    expect(
      needsHelp(
        "Na stronie produktu powiększ przycisk Kup i nie zmieniaj menu",
      ),
    ).toBe(false);
    expect(needsHelp("  ")).toBe(false);
    expect(needsHelp("/compact")).toBe(false);
  });

  it("turns only Nie wiem into questions for the agent", () => {
    const answers = Object.fromEntries(
      kind("fix").questions.map((q) => [q.id, null]),
    );
    const out = buildPrompt(wizard, kind("fix"), "napraw", answers, [], false);
    expect(out.text).toBe(
      `napraw. ${wizard.labels.askAbout}: ${kind("fix")
        .questions.map((q) => q.askAbout)
        .join(", ")}.`,
    );
    expect(reasons(kind("fix"), answers)).toHaveLength(4);
    const skipped = buildPrompt(wizard, kind("fix"), "napraw", {}, [], false);
    expect(skipped).toMatchObject({ text: "napraw.", added: [] });
  });

  it("cleans like sanitize.rs", () => {
    expect(cleanPrompt(' say "hi" & ^x |\r\n<a> 100%\t!b `c` ').text).toBe(
      "say hi x a 100 b c",
    );
    const out = buildPrompt(
      wizard,
      kind("fix"),
      "pomocy!",
      { "fix-error": "Error:\n<null>." },
      [],
      false,
    );
    expect(out.text).toBe("pomocy. Treść błędu: Error: null.");
  });

  it("reports the limit and does not cut", () => {
    const long = "ł".repeat(2500);
    const out = buildPrompt(wizard, kind("app"), long, {}, [], false);
    expect(out.tooLong).toBe(true);
    expect(out.text).toHaveLength(2501);
    expect(cleanPrompt("a".repeat(2000)).tooLong).toBe(false);
  });

  it("has pack texts that survive the cleaning", () => {
    const texts = JSON.stringify(wizard, (key, value) =>
      typeof value === "string" && cleanPrompt(value).text !== value
        ? `CHANGED ${value}`
        : value,
    );
    expect(texts).not.toContain("CHANGED");
  });
});
