/** The part of an xterm buffer that is read (`terminal.buffer.active`). */
export interface TextBuffer {
  length: number;
  getLine(
    i: number,
  ):
    | { isWrapped: boolean; translateToString(trimRight?: boolean): string }
    | undefined;
}

export const MAX_TERMINAL_CHARS = 8000;

/** Plain text of a terminal: wrapped rows joined, no empty lines at the end, the last `max` characters. */
export function bufferText(
  buffer: TextBuffer,
  max = MAX_TERMINAL_CHARS,
): string {
  const lines: string[] = [];
  for (let i = 0; i < buffer.length; i++) {
    const line = buffer.getLine(i);
    if (!line) continue;
    // A row that goes on in the next one keeps its trailing spaces.
    const text = line.translateToString(!buffer.getLine(i + 1)?.isWrapped);
    if (line.isWrapped && lines.length) lines[lines.length - 1] += text;
    else lines.push(text);
  }
  while (lines.length && !lines[lines.length - 1].trim()) lines.pop();
  const end = lines.join("\n").slice(-max);
  // The cut must not leave half of a surrogate pair.
  return /^[\uDC00-\uDFFF]/.test(end) ? end.slice(1) : end;
}
