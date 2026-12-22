/**
 * The terminal docked in the Git tab: one PowerShell per project. A command is typed only at an
 * empty prompt in the project folder, never into a running program or a password question.
 */
import type { SessionStatus } from "$lib/types";

export const BUSY = "A command is still running in the Git terminal";
export const NOT_READY =
  "The Git terminal shows no PowerShell prompt yet; try again when it does";
export const WRONG_FOLDER =
  "The Git terminal did not open in the project folder; check your PowerShell profile";
export const CLOSED = "The Git terminal was closed before the command ran";

const POLL_MS = 200;
const START_TIMEOUT_MS = 20_000;

/** Window titles and other OSC strings. */
// eslint-disable-next-line no-control-regex
const OSC = /\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)/g;
/** The cursor jumps elsewhere: what follows does not continue the line. */
// eslint-disable-next-line no-control-regex
const JUMP = /\x1b\[[0-9;]*[Hf]/g;
// eslint-disable-next-line no-control-regex
const ESCAPE = /\x1b(?:\[[0-?]*[ -/]*[@-~]|[ -/]*[0-Z\\^-~])/g;

/** `PS C:\x>` with nothing after it. The path may be broken over a few lines; `(env)` is conda or venv. */
const PROMPT =
  /(?:^|\n)(?:\([^()\n]*\) )?PS (?:Microsoft\.PowerShell\.Core\\FileSystem::)?((?:[A-Za-z]\w*:|\\\\)[^<>"|?*:\n]*(?:\n[^<>"|?*:\n]*){0,3})>\s*$/;

/** Folder of the empty prompt the output ends with; null when something runs or text is typed.
 *  Typed text that was erased again still counts as typed, until the next prompt. */
export function promptFolder(output: string): string | null {
  const plain = output
    .slice(-4000)
    .replace(OSC, "")
    .replace(JUMP, "\n")
    .replace(ESCAPE, "")
    .replace(/\r\n?/g, "\n");
  return PROMPT.exec(plain)?.[1].replaceAll("\n", "") ?? null;
}

const normal = (path: string) =>
  path.replaceAll("/", "\\").replace(/\\+$/, "").toLowerCase();

export const sameFolder = (a: string, b: string) => normal(a) === normal(b);

export interface GitProject {
  id: string;
  path: string;
}

/** What the runner needs from 2O; the store connects it, tests fake it. */
export interface TerminalPort {
  /** The project's docked session. */
  session(projectId: string): { id: string; status: SessionStatus } | undefined;
  /** Starts a new docked session in place of the current one; returns its id. */
  open(project: GitProject): Promise<string>;
  /** Everything the session printed; null when it is gone. */
  output(id: string): Promise<string | null>;
  write(id: string, data: string): Promise<void>;
  sleep(ms: number): Promise<void>;
  /** The command ended (the prompt is back) or its terminal is gone. */
  idle(projectId: string): void;
}

export class GitRunner {
  /** Projects with a click being handled: a second one must not start or type anything. */
  private handling = new Set<string>();
  /** Output at the moment of typing: the same output still shows the old, empty prompt. */
  private typedAt = new Map<string, string>();

  constructor(private port: TerminalPort) {}

  /** Types the command into the Git terminal; returns why it could not, or null. */
  async run(project: GitProject, command: string): Promise<string | null> {
    if (this.handling.has(project.id)) return BUSY;
    this.handling.add(project.id);
    try {
      return await this.send(project, command);
    } finally {
      this.handling.delete(project.id);
    }
  }

  private async send(p: GitProject, command: string): Promise<string | null> {
    const current = this.port.session(p.id);
    if (current && current.status !== "exited") {
      const out = await this.port.output(current.id);
      if (out !== null) {
        const folder = this.folderIn(current.id, out);
        if (folder === null) return BUSY;
        if (sameFolder(folder, p.path))
          return this.type(p.id, current.id, out, command);
      }
    }
    const id = await this.port.open(p);
    for (let waited = 0; waited < START_TIMEOUT_MS; waited += POLL_MS) {
      if (!this.alive(p.id, id)) return CLOSED;
      const out = await this.port.output(id);
      const folder = out === null ? null : promptFolder(out);
      if (out !== null && folder !== null)
        return sameFolder(folder, p.path)
          ? this.type(p.id, id, out, command)
          : WRONG_FOLDER;
      await this.port.sleep(POLL_MS);
    }
    return NOT_READY;
  }

  private alive(projectId: string, id: string): boolean {
    const s = this.port.session(projectId);
    return s?.id === id && s.status !== "exited";
  }

  private folderIn(id: string, output: string): string | null {
    return output === this.typedAt.get(id) ? null : promptFolder(output);
  }

  private async type(
    projectId: string,
    id: string,
    output: string,
    command: string,
  ): Promise<null> {
    await this.port.write(id, `${command}\r`);
    this.typedAt.set(id, output);
    void this.watch(projectId, id);
    return null;
  }

  private async watch(projectId: string, id: string) {
    do {
      await this.port.sleep(POLL_MS * 2);
      const out = await this.port.output(id);
      if (out === null || this.folderIn(id, out) !== null) break;
    } while (this.alive(projectId, id));
    this.port.idle(projectId);
  }
}
