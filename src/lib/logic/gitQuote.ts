/**
 * Values for Git commands that are typed into a Windows PowerShell 5.1 terminal. Branch and file names
 * come from other people, so a value passes a strict allow-list first and is single-quoted after that.
 * A refused value is an error; it is never repaired into a different one.
 */
export type Quoted = { ok: true; value: string } | { ok: false; error: string };

export const BAD_BRANCH = "This branch name cannot be used in a command";
export const BAD_REMOTE = "This server name cannot be used in a command";
export const BAD_FILE = "This file name cannot be used in a command";
export const BAD_REPO = "This repository path cannot be used in a command";
export const BAD_HASH = "This is not a commit hash";
export const BAD_URL =
  "Enter an https:// or git@host:path address without a login, password or special characters";
export const NO_FILES = "Select a file first";
export const TOO_MANY = "Select fewer files or use Stage all";
export const NO_MESSAGE = "Write a message first";
export const BAD_MESSAGE =
  "The message cannot contain double or curly quotes or control characters, or end with \\";

export const MAX_FILES = 50;

/** No `:` or leading `+`: in `git push` they would delete or overwrite a branch on the server. */
const BRANCH = /^[\p{L}\p{N}_][\p{L}\p{N}._/@+#-]*$/u;
/**
 * Like `FOLDER` in `skillCommands.ts`, but relative. A colon only comes first, so `C:` is refused.
 * No backslash: Git prints `/`, and on Windows it would read a file named `a\b` as `a/b`.
 */
const FILE = /^:?[\p{L}\p{M}\p{N} _.()[\]{}+@#~*?/-]+$/u;
/** Git would read these as a pattern or as pathspec magic. */
const PATTERN = /[[\]*?]|^:/;
const HASH = /^[0-9a-f]{7,64}$/i;
/** No `?`, `#` or `%`, so a token cannot hide in a query. */
const HTTPS =
  /^https:\/\/[A-Za-z0-9][A-Za-z0-9.-]*(?::\d+)?\/[A-Za-z0-9._~/@+-]+$/;
const SSH =
  /^git@[A-Za-z0-9][A-Za-z0-9.-]*:[A-Za-z0-9._~/][A-Za-z0-9._~/@+-]*$/;
/** Curly quotes end a PowerShell string like `'` and `"` do; `"` also breaks the argument for git. */
const UNSAFE_TEXT = /["‘’‚‛“”„\p{Cc}\p{Cs}\p{Zl}\p{Zp}]/u;

const refuse = (error: string): Quoted => ({ ok: false, error });

/** Doubled `'` is the only escape PowerShell needs inside `'…'`. */
const quote = (value: string) => `'${value.replaceAll("'", "''")}'`;

const check = (value: string, valid: boolean, error: string): Quoted =>
  valid ? { ok: true, value: quote(value) } : refuse(error);

export const quoteBranch = (name: string, error = BAD_BRANCH): Quoted =>
  check(name, BRANCH.test(name) && !name.includes(".."), error);

/** Path below the repository. `.` is refused too: `git restore -- .` would discard everything. */
export function quotePath(path: string, error = BAD_FILE): Quoted {
  // Git lists a new folder as `folder/`.
  const parts = path.replace(/\/$/, "").split("/");
  const inside = parts.every((p) => p !== "" && p !== "." && p !== "..");
  return check(path, inside && FILE.test(path), error);
}

/** Every file, separated by spaces. `literal`: Git must not read the names as patterns. */
export function quoteFiles(
  files: string[],
):
  { ok: true; value: string; literal: boolean } | { ok: false; error: string } {
  if (files.length === 0) return { ok: false, error: NO_FILES };
  if (files.length > MAX_FILES) return { ok: false, error: TOO_MANY };
  const quoted: string[] = [];
  for (const file of files) {
    const result = quotePath(file);
    if (!result.ok) return { ok: false, error: `${BAD_FILE}: ${file}` };
    quoted.push(result.value);
  }
  const literal = files.some((f) => PATTERN.test(f));
  return { ok: true, value: quoted.join(" "), literal };
}

/** `-m '<subject>'` and, for the lines below the first one, a second `-m '<body>'`. */
export function messageFlags(message: string): Quoted {
  const [subject, ...rest] = message
    .trim()
    .split(/\r?\n/)
    .map((line) => line.trim());
  const body = rest.filter((line) => line !== "").join(" ");
  if (subject === "") return refuse(NO_MESSAGE);
  const parts = body === "" ? [subject] : [subject, body];
  // Windows PowerShell adds `"` around an argument with spaces, and a final `\` would escape it.
  if (parts.some((p) => UNSAFE_TEXT.test(p) || p.endsWith("\\"))) {
    return refuse(BAD_MESSAGE);
  }
  return { ok: true, value: parts.map((p) => `-m ${quote(p)}`).join(" ") };
}

/** Not quoted: only hexadecimal digits are left. */
export const checkHash = (hash: string): Quoted =>
  HASH.test(hash) ? { ok: true, value: hash } : refuse(BAD_HASH);

export function quoteUrl(url: string): Quoted {
  const value = url.trim();
  return check(value, HTTPS.test(value) || SSH.test(value), BAD_URL);
}
