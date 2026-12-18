export interface GlossaryEntry {
  term: string;
  description: string;
}

const SEPARATOR = /\s+[—–]\s+/;

function cleanText(raw: string): string {
  return raw.replace(/`/g, "").replace(/;\s*$/, "").trim();
}

/**
 * Parse the "Słowniczek" section from the orchestrator instructions.
 * Format: a line starting with "Słowniczek", followed by "- term — description;" lines.
 */
export function parseGlossary(text: string): GlossaryEntry[] {
  const lines = text.split(/\r?\n/);
  const start = lines.findIndex((line) =>
    line
      .trim()
      .replace(/^#+\s*/, "")
      .startsWith("Słowniczek"),
  );
  if (start === -1) return [];

  const entries: GlossaryEntry[] = [];
  for (let i = start + 1; i < lines.length; i++) {
    const trimmed = lines[i].trim();
    if (!trimmed) {
      if (entries.length > 0) break;
      continue;
    }
    if (!trimmed.startsWith("- ")) {
      if (entries.length > 0) break;
      continue;
    }
    const body = trimmed.slice(2);
    const match = SEPARATOR.exec(body);
    if (!match) continue;
    const term = cleanText(body.slice(0, match.index));
    const description = cleanText(body.slice(match.index + match[0].length));
    if (term && description) entries.push({ term, description });
  }
  return entries;
}

/** Case-insensitive search across both term and description. */
export function filterGlossary(
  entries: GlossaryEntry[],
  query: string,
): GlossaryEntry[] {
  const needle = query.trim().toLocaleLowerCase();
  if (!needle) return entries;
  return entries.filter(
    (entry) =>
      entry.term.toLocaleLowerCase().includes(needle) ||
      entry.description.toLocaleLowerCase().includes(needle),
  );
}
