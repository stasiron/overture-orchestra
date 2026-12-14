import { describe, expect, it } from "vitest";
import type { Project } from "$lib/types";
import { sortProjects } from "./projects";

const p = (name: string): Project => ({
  id: name,
  name,
  path: `C:/${name}`,
  color: "#E4572E",
  githubEnabled: false,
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
