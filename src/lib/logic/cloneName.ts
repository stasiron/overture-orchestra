/**
 * Helpers for cloning a repository from an address: suggest a safe folder name
 * and recognize the "not a git repository" error before a clone succeeds.
 */

const ALLOWED = /^[\p{L}\p{N}._-]+$/u;
const RESERVED = /^(con|prn|aux|nul|com[0-9¹²³]|lpt[0-9¹²³])(\.|$)/i;

/**
 * Extracts a folder name from an `https://` or `git@host:path` address.
 * Returns "" when no usable repository name can be read.
 */
export function suggestCloneName(url: string): string {
  const trimmed = url.trim().replace(/\/+$/, "");
  if (!trimmed) return "";
  let path: string;
  if (/^https?:\/\//i.test(trimmed)) {
    const rest = trimmed.replace(/^https?:\/\//i, "");
    const slash = rest.indexOf("/");
    if (slash < 0) return "";
    path = rest.slice(slash + 1);
  } else {
    const colon = trimmed.indexOf(":");
    if (colon < 0) return "";
    path = trimmed.slice(colon + 1);
  }
  const last = path.split("/").filter(Boolean).pop() ?? "";
  const stripped = last.replace(/\.git$/i, "").replace(/\.+$/, "");
  if (
    !stripped ||
    stripped === "." ||
    stripped.includes("..") ||
    stripped.toLowerCase() === ".git" ||
    !ALLOWED.test(stripped) ||
    RESERVED.test(stripped)
  ) {
    return "";
  }
  return stripped;
}

/** True when `git_snapshot` failed because the folder is not a git repository yet. */
export function isNotGitRepo(error: string | null): boolean {
  return error !== null && /not a git repository/i.test(error);
}
