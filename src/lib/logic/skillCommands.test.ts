import { describe, expect, it } from "vitest";
import type { Provider } from "$lib/types";
import {
  BAD_NAME,
  BAD_PATH,
  BAD_SOURCE,
  NO_PROVIDER,
  copyToAllCommand,
  installCommand,
  removeCommand,
  updateCommand,
} from "./skillCommands";
import { ATTACKS } from "./skillCommands.test-helpers";

const all: Provider[] = ["claude", "antigravity", "codex"];

const command = (result: ReturnType<typeof installCommand>) =>
  result.ok ? result.command : result.error;

describe("installCommand", () => {
  it("installs a repo for every given provider", () => {
    expect(command(installCommand("  vercel-labs/agent-skills ", all))).toBe(
      "npx skills add 'vercel-labs/agent-skills' -g -a claude-code -a antigravity-cli -a codex",
    );
  });

  it("takes a ref and https addresses", () => {
    for (const source of [
      "owner/.github@v1.2.3",
      "https://github.com/o/r/tree/main/skills/x",
      "https://example.com:8080/a?b=c#d",
    ]) {
      expect(command(installCommand(source, ["claude"]))).toBe(
        `npx skills add '${source}' -g -a claude-code`,
      );
    }
  });

  it("refuses other sources", () => {
    for (const source of [
      "",
      "name",
      "-y",
      "-o/repo",
      "o/-r --bypass-audit",
      "o/..",
      "o/r extra",
      "http://example.com",
      "C:\\skills\\x",
      "https://x/a&b",
    ]) {
      expect(installCommand(source, all)).toEqual({
        ok: false,
        error: BAD_SOURCE,
      });
    }
  });

  it("refuses injections", () => {
    for (const attack of ATTACKS) {
      for (const base of ["owner/repo", "https://github.com/o/r"]) {
        expect(installCommand(`${base}${attack}`, all).ok).toBe(false);
      }
    }
  });

  it("needs a provider the skills CLI knows", () => {
    for (const providers of [[], ["custom"]] as Provider[][]) {
      expect(installCommand("o/r", providers)).toEqual({
        ok: false,
        error: NO_PROVIDER,
      });
    }
  });
});

describe("copyToAllCommand", () => {
  it("quotes a folder with spaces and names only the missing providers", () => {
    const path = "C:\\Users\\Zażółć Jan\\.claude/skills\\my skill (2)\\";
    expect(command(copyToAllCommand(path, ["antigravity"]))).toBe(
      "npx skills add 'C:\\Users\\Zażółć Jan\\.claude/skills\\my skill (2)' -g -a antigravity-cli",
    );
    expect(copyToAllCommand("/home/a b/skills/x", ["codex"]).ok).toBe(true);
  });

  it("refuses relative paths and injections", () => {
    for (const path of ["skills/x", "-y", "owner/repo", "C:", ""]) {
      expect(copyToAllCommand(path, all)).toEqual({
        ok: false,
        error: BAD_PATH,
      });
    }
    for (const attack of ATTACKS) {
      expect(copyToAllCommand(`C:\\skills\\x${attack}`, all).ok).toBe(false);
    }
  });

  it("does nothing when no provider is missing", () => {
    expect(copyToAllCommand("C:\\skills\\x", []).ok).toBe(false);
  });
});

describe("updateCommand and removeCommand", () => {
  it("names the skill, globally, without skipping questions", () => {
    expect(command(updateCommand("apple-design"))).toBe(
      "npx skills update 'apple-design' -g",
    );
    expect(command(removeCommand("My Skill"))).toBe(
      "npx skills remove 'My Skill' -g",
    );
  });

  it("refuses bad names and injections", () => {
    const bad = ["", "-y", "--all", "*", ...ATTACKS.map((a) => `x${a}`)];
    for (const name of bad) {
      expect(updateCommand(name)).toEqual({ ok: false, error: BAD_NAME });
      expect(removeCommand(name)).toEqual({ ok: false, error: BAD_NAME });
    }
  });
});
