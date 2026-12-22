import { describe, expect, it } from "vitest";
import type { SessionStatus } from "$lib/types";
import * as gt from "./gitTerminal";

const project = { id: "p1", path: "C:/work/app" };
const PROMPT = "PS C:\\work\\app> ";

/** A fake 2O: `outputs` by session id; `started` is what a new session prints. */
function fake(started: string | null = PROMPT) {
  const state = {
    current: undefined as { id: string; status: SessionStatus } | undefined,
    outputs: {} as Record<string, string | null>,
    written: [] as [string, string][],
    opened: 0,
    idle: 0,
    onSleep: () => {},
  };
  const port: gt.TerminalPort = {
    session: () => state.current,
    open: async () => {
      const id = `new${++state.opened}`;
      state.outputs[id] = started ?? "";
      state.current = { id, status: "running" };
      return id;
    },
    output: async (id) => state.outputs[id] ?? null,
    write: async (id, data) => void state.written.push([id, data]),
    // A real turn of the event loop, so the watcher never starves the test.
    sleep: () =>
      new Promise((done) =>
        setTimeout(() => {
          state.onSleep();
          done();
        }, 0),
      ),
    idle: () => void state.idle++,
  };
  const use = (output: string, status: SessionStatus = "running") => {
    state.current = { id: "s1", status };
    state.outputs.s1 = output;
  };
  const end = () => (state.current = undefined);
  return { state, use, end, runner: new gt.GitRunner(port) };
}

describe("GitRunner", () => {
  it("types into the open terminal at the project's prompt", async () => {
    const f = fake();
    f.use(PROMPT, "waiting");
    expect(await f.runner.run(project, "git fetch")).toBeNull();
    expect(f.state.written).toEqual([["s1", "git fetch\r"]]);
    expect(f.state.opened).toBe(0);
    f.end();
  });

  it("types nothing while something runs, asks or is being typed", async () => {
    for (const rest of ["git pull\r\n", "git st", "x\r\nPassword: "]) {
      const f = fake();
      f.use(PROMPT + rest);
      expect(await f.runner.run(project, "git fetch")).toBe(gt.BUSY);
      expect(f.state.written).toEqual([]);
      expect(f.state.opened).toBe(0);
    }
  });

  it("opens a new terminal after cd, exit or a lost session", async () => {
    const cases: [string, SessionStatus][] = [
      ["PS C:\\work> ", "waiting"],
      [PROMPT, "exited"],
    ];
    for (const [output, status] of cases) {
      const f = fake();
      f.use(output, status);
      expect(await f.runner.run(project, "git fetch")).toBeNull();
      expect(f.state.written).toEqual([["new1", "git fetch\r"]]);
      f.end();
    }
    const lost = fake();
    lost.state.current = { id: "gone", status: "running" };
    expect(await lost.runner.run(project, "git fetch")).toBeNull();
    expect(lost.state.opened).toBe(1);
    lost.end();
  });

  it("opens one terminal and types once on two quick clicks", async () => {
    const f = fake();
    const both = await Promise.all([
      f.runner.run(project, "git fetch"),
      f.runner.run(project, "git pull"),
    ]);
    expect(both).toEqual([null, gt.BUSY]);
    // The terminal did not echo the first command yet: its prompt still looks empty.
    expect(await f.runner.run(project, "git pull")).toBe(gt.BUSY);
    expect(f.state.opened).toBe(1);
    expect(f.state.written).toEqual([["new1", "git fetch\r"]]);
    f.end();
  });

  it("reports the end of a command once and then takes the next one", async () => {
    const f = fake();
    f.use(PROMPT);
    await f.runner.run(project, "git fetch");
    expect(f.state.idle).toBe(0);
    f.state.outputs.s1 += `git fetch\r\n${PROMPT}`;
    await new Promise((done) => setTimeout(done, 30));
    expect(f.state.idle).toBe(1);
    expect(await f.runner.run(project, "git pull")).toBeNull();
    expect(f.state.written).toHaveLength(2);
    f.end();
  });

  it("does not type when the new terminal is elsewhere, silent or closed", async () => {
    const elsewhere = fake("PS C:\\Users\\me> ");
    expect(await elsewhere.runner.run(project, "x")).toBe(gt.WRONG_FOLDER);
    const silent = fake(null);
    expect(await silent.runner.run(project, "x")).toBe(gt.NOT_READY);
    const closed = fake(null);
    closed.state.onSleep = closed.end;
    expect(await closed.runner.run(project, "x")).toBe(gt.CLOSED);
    for (const f of [elsewhere, silent, closed])
      expect(f.state.written).toEqual([]);
  });

  it("frees the project after a failed start", async () => {
    const failing = new gt.GitRunner({
      session: () => undefined,
      open: () => Promise.reject(new Error("no shell")),
    } as unknown as gt.TerminalPort);
    await expect(failing.run(project, "x")).rejects.toThrow("no shell");
    await expect(failing.run(project, "x")).rejects.toThrow("no shell");
  });
});
