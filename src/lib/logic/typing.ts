/** Whether a waiting agent is at its input box, judged from the end of its output:
 *  a "trust this folder?" question is waiting too, and text typed there would be lost. */
export function readyForText(output: string): boolean {
  // Escape sequences out, so words split by colours still match.
  // eslint-disable-next-line no-control-regex
  const plain = output.slice(-4000).replace(/\x1b\[[0-9;?]*[A-Za-z]/g, "");
  return !/trust (the files|this folder)|do you trust/i.test(plain);
}
