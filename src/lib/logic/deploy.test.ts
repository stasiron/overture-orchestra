import { describe, expect, it } from "vitest";
import type { Deployment } from "$lib/types";
import {
  formatDateTime,
  oneLine,
  rollbackPrompt,
  shortSha,
  stateColor,
} from "./deploy";

const dep = (partial: Partial<Deployment>): Deployment => ({
  source: "github",
  id: 1,
  environment: "Production",
  production: true,
  gitRef: null,
  sha: "abcdef1234567890",
  state: "success",
  url: null,
  createdMs: new Date(2026, 11, 10, 20, 35).getTime(),
  description: null,
  ...partial,
});

describe("deploy labels", () => {
  it("colours states and shortens commits", () => {
    expect(stateColor("failure")).toBe("var(--danger)");
    expect(stateColor("unknown")).toBe("var(--text-muted)");
    expect(shortSha("abcdef1234")).toBe("abcdef1");
    expect(shortSha(null)).toBe("—");
  });

  it("keeps typed text on one line", () => {
    expect(oneLine("a\r\nb\n\n  c\t d ")).toBe("a b c d");
  });

  it("writes a rollback request without Enter", () => {
    const p = rollbackPrompt("Production", dep({ gitRef: "main" }));
    expect(p).not.toMatch(/[\r\n]/);
    expect(p).toContain("`Production`");
    expect(p).toContain("`abcdef1` (ref `main`)");
    expect(p).toContain("2026-12-10 20:35");
    expect(rollbackPrompt("Preview", dep({})).includes("ref")).toBe(false);
  });
});

describe("formatDateTime", () => {
  it("shows local date, hour and minute with leading zeros", () => {
    const ms = new Date(2026, 0, 5, 7, 3).getTime();
    expect(formatDateTime(ms)).toBe("2026-01-05 07:03");
  });
});
