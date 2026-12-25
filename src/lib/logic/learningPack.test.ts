import { describe, expect, it } from "vitest";
import { buildPack, EVENTS } from "../../../scripts/build-learning-pack.mjs";
import { GIT_ACTIONS } from "./gitCommands";
import { projectTabs } from "./projectAi";

const ROOT = "../../../learning-pack/";
const sources: Record<string, string> = Object.fromEntries(
  Object.entries(
    import.meta.glob("../../../learning-pack/**/*", {
      query: "?raw",
      import: "default",
      eager: true,
    }),
  ).map(([path, text]) => [path.slice(ROOT.length), text as string]),
);

const concept = {
  id: "commit",
  topic: "git",
  title: "Commit",
  short: "a",
  full: "b",
  why: "c",
  example: "",
};
const labels = Object.fromEntries(
  "knock more known close why example openLearn quietHour hello"
    .split(" ")
    .map((k) => [k, k]),
);
const good: Record<string, string> = {
  "pack.json": JSON.stringify({ format: 1, language: "pl", labels }),
  "buddy/buddy.json": JSON.stringify({ id: "bit", name: "Bit" }),
  ...Object.fromEntries(
    ["idle", "walk", "talk", "think", "sleep"].map((p) => [
      `buddy/${p}.svg`,
      '<svg xmlns="http://www.w3.org/2000/svg"><rect fill="url(#a)"/></svg>',
    ]),
  ),
  "concepts/a.json": JSON.stringify([concept]),
  "reactions/b.json": JSON.stringify([
    { event: "git.commit", concept: "commit", text: "x" },
  ]),
};
const problems = (change: Record<string, string>) =>
  buildPack({ ...good, ...change }, "1.0.0").problems.join("\n");

describe("learning pack", () => {
  it("accepts a good pack", () => {
    const { pack, problems } = buildPack(good, "1.0.0");
    expect(problems).toEqual([]);
    expect(pack).toMatchObject({ version: "1.0.0", wizard: null, places: [] });
  });

  it("reports every problem with its file", () => {
    const out = problems({
      "pack.json": JSON.stringify({ format: 2, language: "pl", labels: {} }),
      "concepts/z.json": JSON.stringify([
        { ...concept, topic: "cooking", short: "x".repeat(161) },
      ]),
      "reactions/b.json": JSON.stringify([
        { event: "git.rebase", concept: "nope", text: "x".repeat(201) },
      ]),
      "wizard.json": "{",
    });
    for (const part of [
      "pack.json: format",
      "labels.hello",
      "z.json",
      "used twice",
      "unknown topic",
      "longer than 160",
      "unknown event",
      'unknown concept "nope"',
      "longer than 200",
      "wizard.json: invalid JSON",
    ])
      expect(out).toContain(part);
  });

  it("accepts the wizard of the repository and drops a bad one", () => {
    const wizard = JSON.parse(sources["wizard.json"]);
    const build = (value: unknown) =>
      buildPack({ ...good, "wizard.json": JSON.stringify(value) }, "1.0.0");
    expect(build(wizard).pack.wizard).toEqual(wizard);

    wizard.kinds[1].id = wizard.kinds[0].id;
    delete wizard.kinds[0].questions[0].missing;
    delete wizard.labels.unknown;
    const { pack, problems } = build(wizard);
    expect(pack.wizard).toBeNull();
    for (const part of ["used twice", "missing must be", "labels: unknown"])
      expect(problems.join("\n")).toContain(part);
  });

  it.each([
    "<svg><script/></svg>",
    '<svg onload="x()"></svg>',
    '<svg><image href="https://example.com/a.png"/></svg>',
    '<svg><image href="a.png"/></svg>',
    "<svg><style>@import 'a.css';</style></svg>",
    '<svg><rect fill="url(//example.com/a)"/></svg>',
    "<p></p>",
  ])("refuses the drawing %s", (svg) => {
    expect(problems({ "buddy/talk.svg": svg })).toContain("buddy/talk.svg");
  });

  it("knows every Git action and tab", () => {
    for (const a of GIT_ACTIONS) expect(EVENTS).toContain(`git.${a}`);
    for (const t of projectTabs(false)) expect(EVENTS).toContain(`tab.${t}`);
  });

  it("builds the sources in the repository", () => {
    const { pack, problems } = buildPack(sources, "1.0.0");
    expect(problems).toEqual([]);
    const events = pack.reactions.map((r: { event: string }) => r.event);
    for (const a of [...GIT_ACTIONS, "conflict", "secret-file"])
      expect(events).toContain(`git.${a}`);
    expect(pack.places.length).toBeGreaterThan(0);
  });

  it("checks places.json and links every id to a data-learn attribute", () => {
    const bad = problems({
      "places.json": JSON.stringify([
        { id: "Bad Id", label: "", about: "x".repeat(151) },
        { id: "git.push", label: "a", about: "b" },
        { id: "git.push", label: "a", about: "b" },
      ]),
    });
    for (const part of ["invalid id", "label", "longer than 150", "used twice"])
      expect(bad).toContain(part);
    const ui = Object.values(
      import.meta.glob("../components/**/*.svelte", {
        query: "?raw",
        import: "default",
        eager: true,
      }),
    ).join("\n");
    const tabs = projectTabs(false);
    for (const p of JSON.parse(sources["places.json"]) as { id: string }[]) {
      const ok = p.id.startsWith("tab.")
        ? tabs.includes(p.id.slice(4) as (typeof tabs)[number]) &&
          ui.includes('data-learn="tab.{t.id}"')
        : ui.includes(`data-learn="${p.id}"`);
      expect(ok, `missing data-learn="${p.id}"`).toBe(true);
    }
  });
});
