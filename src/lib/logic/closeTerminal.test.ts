import { describe, expect, it } from "vitest";
import { closeAction } from "./closeTerminal";

describe("closeAction", () => {
  it("closes an agent at once unless it works", () => {
    expect(closeAction({ kind: "task", status: "waiting" })).toBe("close");
    expect(closeAction({ kind: "shell", status: "exited" })).toBe("close");
  });

  it("needs a second click while the agent works", () => {
    const s = { kind: "task", status: "running" } as const;
    expect(closeAction(s)).toBe("arm");
    expect(closeAction(s, true)).toBe("close");
  });

  it("always asks for a live orchestrator", () => {
    const kind = "orchestrator";
    expect(closeAction({ kind, status: "running" }, true)).toBe("ask");
    expect(closeAction({ kind, status: "waiting" })).toBe("ask");
    expect(closeAction({ kind, status: "exited" })).toBe("close");
  });
});
