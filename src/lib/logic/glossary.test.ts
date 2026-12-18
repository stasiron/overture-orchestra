import { describe, expect, it } from "vitest";
import { filterGlossary, parseGlossary } from "./glossary";

const SAMPLE = `
1. Najpierw rozmowa.

Słowniczek (tych pojęć używa 2O i człowiek):
- projekt — folder użytkownika z jednym lub kilkoma repozytoriami, otwarty w 2O;
- plan — plik \`.tasks/<slug>.plan.json\` w repozytorium, lista kroków jednego zlecenia;
- done — \`"done": true\` w głównym planie: krok jest scalony; dopiero wtedy zależne kroki stają się gotowe;
- poziom — poziom myślenia (\`effort\`) wybrany z poziomów profilu.

Inna sekcja po słowniczku:
- nie pojęcie — nie powinno trafić do słowniczka;
`;

describe("parseGlossary", () => {
  it("parses terms and descriptions from the Słowniczek section", () => {
    const entries = parseGlossary(SAMPLE);
    expect(entries).toEqual([
      {
        term: "projekt",
        description:
          "folder użytkownika z jednym lub kilkoma repozytoriami, otwarty w 2O",
      },
      {
        term: "plan",
        description:
          "plik .tasks/<slug>.plan.json w repozytorium, lista kroków jednego zlecenia",
      },
      {
        term: "done",
        description:
          '"done": true w głównym planie: krok jest scalony; dopiero wtedy zależne kroki stają się gotowe',
      },
      {
        term: "poziom",
        description: "poziom myślenia (effort) wybrany z poziomów profilu.",
      },
    ]);
  });

  it("returns an empty list when the section is missing", () => {
    expect(
      parseGlossary("1. Instrukcja bez słowniczka.\n- punkt — opis;"),
    ).toEqual([]);
    expect(parseGlossary("")).toEqual([]);
  });

  it("strips trailing semicolons and backticks in both term and description", () => {
    const text = [
      "Słowniczek:",
      "- `worktree` — osobny katalog dla `2o/<slug>/step-N`;",
      "- `targetBranch` — gałąź planu; bez średnika na końcu;  ",
    ].join("\r\n");

    expect(parseGlossary(text)).toEqual([
      {
        term: "worktree",
        description: "osobny katalog dla 2o/<slug>/step-N",
      },
      {
        term: "targetBranch",
        description: "gałąź planu; bez średnika na końcu",
      },
    ]);
  });
});

describe("filterGlossary", () => {
  const entries = parseGlossary(SAMPLE);

  it("returns all entries when the query is blank", () => {
    expect(filterGlossary(entries, "   ")).toEqual(entries);
  });

  it("matches terms and descriptions case-insensitively", () => {
    expect(filterGlossary(entries, "EFFORT").map((e) => e.term)).toEqual([
      "poziom",
    ]);
    expect(filterGlossary(entries, "PLAN").map((e) => e.term)).toEqual([
      "plan",
      "done",
    ]);
  });
});
