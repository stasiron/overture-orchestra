import { promptFolder } from "./gitTerminal";

/** Whether a waiting agent is at its input box, judged from the end of its output:
 *  a "trust this folder?" question is waiting too, and text typed there would be lost. */
export function readyForText(output: string): boolean {
  // Escape sequences out, so words split by colours still match.
  // eslint-disable-next-line no-control-regex
  const plain = output.slice(-4000).replace(/\x1b\[[0-9;?]*[A-Za-z]/g, "");
  return !/trust (the files|this folder)|do you trust/i.test(plain);
}

const POLL_MS = 200;
const pause = () => new Promise<void>((done) => setTimeout(done, POLL_MS));

/** Waits until a new PowerShell shows its empty prompt; false when it is gone or shows none in 20 s. */
export async function untilPrompt(
  output: () => Promise<string | null>,
  sleep = pause,
): Promise<boolean> {
  for (let waited = 0; waited < 20_000; waited += POLL_MS) {
    const out = await output().catch(() => null);
    if (out === null) return false;
    if (promptFolder(out) !== null) return true;
    await sleep();
  }
  return false;
}
