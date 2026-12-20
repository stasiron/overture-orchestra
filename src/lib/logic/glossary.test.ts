import { describe, expect, it } from "vitest";
import {
  filterGlossary,
  findGlossaryEntry,
  groupGlossary,
  parseGlossary,
} from "./glossary";

const SAMPLE = `
1. Najpierw rozmowa.

Słowniczek (tych pojęć używa 2O i człowiek):
- projekt — folder użytkownika z jednym lub kilkoma repozytoriami, otwarty w 2O;
- plan — plik \`.tasks/<slug>.plan.json\` w repozytorium, lista kroków jednego zlecenia;
- done — \`"done": true\` w głównym planie: krok jest scalony; dopiero wtedy zależne kroki stają się gotowe;
- poziom — poziom myślenia (\`effort\`) wybrany z poziomów profilu.

Inna sekcja po słowniczku.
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
        group: "",
      },
      {
        term: "plan",
        description:
          "plik .tasks/<slug>.plan.json w repozytorium, lista kroków jednego zlecenia",
        group: "",
      },
      {
        term: "done",
        description:
          '"done": true w głównym planie: krok jest scalony; dopiero wtedy zależne kroki stają się gotowe',
        group: "",
      },
      {
        term: "poziom",
        description: "poziom myślenia (effort) wybrany z poziomów profilu.",
        group: "",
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
        group: "",
      },
      {
        term: "targetBranch",
        description: "gałąź planu; bez średnika na końcu",
        group: "",
      },
    ]);
  });
});

describe("parseGlossary groups", () => {
  it("assigns entries to groups and allows blank lines between them", () => {
    const text = [
      "Słowniczek:",
      "Plany i kroki:",
      "- plan — plik planu;",
      "",
      "Stany:",
      "- Ready — krok gotowy;",
      "- Blocked — krok czeka;",
      "",
      "Koniec dokumentu",
      "- nie — pojęcie;",
    ].join("\n");
    expect(parseGlossary(text)).toEqual([
      { term: "plan", description: "plik planu", group: "Plany i kroki" },
      { term: "Ready", description: "krok gotowy", group: "Stany" },
      { term: "Blocked", description: "krok czeka", group: "Stany" },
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

describe("groupGlossary & findGlossaryEntry", () => {
  it("groups entries preserving order and finds terms case-insensitively", () => {
    const entries = parseGlossary(
      "Słowniczek:\nPlany:\n- plan — plik;\nStany:\n- Ready — gotowy;\nPlany:\n- krok — zmiana;",
    );
    expect(
      groupGlossary(entries).map((g) => [
        g.group,
        g.entries.map((e) => e.term),
      ]),
    ).toEqual([
      ["Plany", ["plan", "krok"]],
      ["Stany", ["Ready"]],
    ]);
    expect(findGlossaryEntry(entries, "ready")?.description).toBe("gotowy");
    expect(findGlossaryEntry(entries, "missing")).toBeUndefined();
    expect(findGlossaryEntry(entries, "  ")).toBeUndefined();
  });
});
