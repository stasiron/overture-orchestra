import { describe, expect, it } from "vitest";
import { isNotGitRepo, suggestCloneName } from "./cloneName";

describe("suggestCloneName", () => {
  it("extracts repository names from https and ssh addresses", () => {
    expect(suggestCloneName("https://github.com/org/my-app")).toBe("my-app");
    expect(suggestCloneName("https://github.com/org/my-app.git")).toBe(
      "my-app",
    );
    expect(suggestCloneName("https://github.com/org/my-app.GIT")).toBe(
      "my-app",
    );
    expect(suggestCloneName("https://github.com/org/my-app/")).toBe("my-app");
    expect(suggestCloneName("https://github.com/org/my-app.git///")).toBe(
      "my-app",
    );
    expect(suggestCloneName("git@github.com:a/b.git")).toBe("b");
    expect(suggestCloneName("git@host:org/sub/demo_1.0.git/")).toBe("demo_1.0");
    expect(suggestCloneName("git@host:solo.git")).toBe("solo");
  });

  it("returns empty string for missing, unsafe or reserved names", () => {
    expect(suggestCloneName("")).toBe("");
    expect(suggestCloneName("   ")).toBe("");
    expect(suggestCloneName("https://github.com")).toBe("");
    expect(suggestCloneName("https://github.com/")).toBe("");
    expect(suggestCloneName("git@github.com:")).toBe("");
    expect(suggestCloneName("https://github.com/org/.git")).toBe("");
    expect(suggestCloneName("https://github.com/org/..")).toBe("");
    expect(suggestCloneName("https://github.com/org/con.git")).toBe("");
    expect(suggestCloneName("https://github.com/org/a..b.git")).toBe("");
  });
});

describe("isNotGitRepo", () => {
  it("matches git's not-a-repository error", () => {
    expect(
      isNotGitRepo(
        "git for-each-ref refs/heads failed: fatal: not a git repository (or any of the parent directories): .git",
      ),
    ).toBe(true);
    expect(isNotGitRepo("Network error")).toBe(false);
    expect(isNotGitRepo(null)).toBe(false);
  });
});
