import { describe, expect, it } from "vitest";
import type { Project } from "$lib/types";
import { mainScreen, notGitNotice, sortProjects } from "./projects";

const p = (name: string): Project => ({
  id: name,
  name,
  path: `C:/${name}`,
  color: "#E4572E",
  githubEnabled: false,
  trustAgyWorktrees: null,
  hideAi: false,
  autoFetch: true,
  learning: true,
});

describe("sortProjects", () => {
  it("sorts by name ignoring case", () => {
    const names = sortProjects([p("osada"), p("Kartograf"), p("alpha")]).map(
      (x) => x.name,
    );
    expect(names).toEqual(["alpha", "Kartograf", "osada"]);
  });
  it("does not mutate the input", () => {
    const input = [p("b"), p("a")];
    sortProjects(input);
    expect(input.map((x) => x.name)).toEqual(["b", "a"]);
  });
});

describe("mainScreen", () => {
  it("shows settings whenever settings are open", () => {
    expect(mainScreen("settings", 0, false)).toBe("settings");
    expect(mainScreen("settings", 3, true)).toBe("settings");
  });
  it("shows the welcome screen when there are no projects", () => {
    expect(mainScreen("project", 0, false)).toBe("welcome");
  });
  it("asks to choose when projects exist but none is selected", () => {
    expect(mainScreen("project", 2, false)).toBe("choose");
  });
  it("shows the overview of all projects", () => {
    expect(mainScreen("now", 2, true)).toBe("now");
  });
  it("shows the skills screen regardless of selection", () => {
    expect(mainScreen("skills", 0, false)).toBe("skills");
    expect(mainScreen("skills", 2, true)).toBe("skills");
  });
  it("shows the learn screen regardless of selection", () => {
    expect(mainScreen("learn", 0, false)).toBe("learn");
    expect(mainScreen("learn", 2, true)).toBe("learn");
  });
  it("shows the selected project", () => {
    expect(mainScreen("project", 2, true)).toBe("project");
  });
});

describe("notGitNotice", () => {
  it("names the project", () => {
    expect(notGitNotice("osada")).toContain('"osada" is not a git repository');
  });
});
