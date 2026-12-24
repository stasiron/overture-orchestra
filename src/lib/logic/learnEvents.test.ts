import { describe, expect, it } from "vitest";
import type { OpenSession, SessionInfo } from "$lib/types";
import type { ChangedFile, WorkStatus } from "$lib/types-git-work";
import {
  gitEvents,
  isSecretFile,
  sessionEvents,
  viewEvent,
  type GitSeen,
} from "./learnEvents";

const session = (p: Partial<SessionInfo> = {}) =>
  ({
    id: "s",
    projectId: "p",
    agentId: "claude",
    cwd: "C:/p",
    title: "Claude",
    conversationId: null,
    status: "running",
    exitCode: null,
    startedAtMs: 200,
    ...p,
  }) as SessionInfo;
const names = (
  before: SessionInfo[],
  now: SessionInfo[],
  pending: OpenSession[] = [],
) => sessionEvents(before, now, 100, pending).events.map((e) => e.name);

describe("session events", () => {
  it("reports a start once, anchored at the terminal", () => {
    expect(sessionEvents([], [session()], 100, []).events).toEqual([
      { name: "agent.started", projectId: "p", anchor: "session.s" },
    ]);
    expect(names([session()], [session()])).toEqual([]);
  });

  it("reports waiting and the end when the status changes", () => {
    const waiting = session({ status: "waiting" });
    expect(names([session()], [waiting])).toEqual(["agent.waiting"]);
    expect(names([waiting], [waiting])).toEqual([]);
    const ended = (exitCode: number | null) =>
      names([waiting], [session({ status: "exited", exitCode })]);
    expect(ended(0)).toEqual(["agent.finished"]);
    expect(ended(1)).toEqual(["agent.failed"]);
    expect(ended(null)).toEqual(["agent.failed"]);
    expect(names([waiting], [])).toEqual([]);
  });

  it("does not start sessions that were there before", () => {
    const old = session({ startedAtMs: 50 });
    expect(names([], [old])).toEqual([]);
    expect(names([old], [{ ...old, status: "waiting" }])).toEqual([
      "agent.waiting",
    ]);
  });

  it("does not start a restored session, but each entry counts once", () => {
    const entry = { ...session(), conversationId: "c" } as never;
    const back = session({ conversationId: "c" });
    expect(names([], [back], [entry])).toEqual([]);
    const two = [back, { ...back, id: "t" }];
    expect(names([], two, [entry])).toEqual(["agent.started"]);
    const other = session({ conversationId: "d" });
    expect(names([], [other], [entry])).toEqual(["agent.started"]);
    expect(sessionEvents([], [back], 100, [entry]).pending).toEqual([]);
  });

  it("ignores PowerShell and the Git terminal", () => {
    const shell = session({ agentId: null });
    expect(names([], [shell])).toEqual([]);
    expect(names([shell], [{ ...shell, status: "waiting" }])).toEqual([]);
  });
});

const file = (path: string, conflicted = false) =>
  ({ path, conflicted }) as ChangedFile;
const status = (...files: ChangedFile[]) => ({ files }) as WorkStatus;

describe("git events", () => {
  it("knows secret files", () => {
    for (const path of [
      ".env",
      "a/.env.local",
      "key.PEM",
      "k/id.key",
      "credentials.json",
    ])
      expect(isSecretFile(path)).toBe(true);
    for (const path of [".env.example", "env", "a.env", "keys.ts", "new/"])
      expect(isSecretFile(path)).toBe(false);
  });

  it("reports a conflict and a secret once per appearance", () => {
    let seen: GitSeen | undefined;
    const read = (...files: ChangedFile[]) => {
      const found = gitEvents(seen, status(...files), "p");
      seen = found.seen;
      return found.events.map((e) => e.name);
    };
    expect(read(file("a", true))).toEqual(["git.conflict"]);
    expect(read(file("a", true), file("b", true))).toEqual([]);
    expect(read(file(".env"))).toEqual(["git.secret-file"]);
    expect(read(file(".env"))).toEqual([]);
    expect(read(file(".env"), file("x.pem"))).toEqual(["git.secret-file"]);
    expect(read()).toEqual([]);
    expect(read(file("a", true), file(".env"))).toEqual([
      "git.secret-file",
      "git.conflict",
    ]);
  });
});

describe("view events", () => {
  const project = { id: "p", hideAi: false };
  it("names the tab or screen on view", () => {
    expect(viewEvent("project", "git", project)).toEqual({
      name: "tab.git",
      projectId: "p",
      anchor: "tab.git",
    });
    expect(viewEvent("skills", "git", project)).toEqual({
      name: "screen.skills",
      projectId: null,
      anchor: null,
    });
    expect(viewEvent("now", "board", null)?.name).toBe("screen.now");
    expect(viewEvent("settings", "board", null)?.name).toBe("screen.settings");
    expect(viewEvent("project", "board", null)).toBeNull();
    expect(viewEvent("learn", "git", project)).toBeNull();
  });

  it("names the tab really shown when AI views are hidden", () => {
    const hidden = { id: "p", hideAi: true };
    expect(viewEvent("project", "board", hidden)?.name).toBe("tab.git");
  });
});
