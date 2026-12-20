export interface GlossaryEntry {
  term: string;
  description: string;
  /** Group heading ("" when the instructions have no groups). */
  group: string;
}

const SEPARATOR = /\s+[—–]\s+/;

function cleanText(raw: string): string {
  return raw.replace(/`/g, "").replace(/;\s*$/, "").trim();
}

/**
 * Parse the "Słowniczek" section from the orchestrator instructions.
 * Format: a line starting with "Słowniczek", then optional "Group name:" lines
 * and "- term — description;" lines. The section ends at the first other line.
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
  let group = "";
  for (let i = start + 1; i < lines.length; i++) {
    const trimmed = lines[i].trim();
    if (!trimmed) continue;
    if (!trimmed.startsWith("- ")) {
      if (!trimmed.endsWith(":")) break;
      group = trimmed.slice(0, -1).trim();
      continue;
    }
    const body = trimmed.slice(2);
    const match = SEPARATOR.exec(body);
    if (!match) continue;
    const term = cleanText(body.slice(0, match.index));
    const description = cleanText(body.slice(match.index + match[0].length));
    if (term && description) entries.push({ term, description, group });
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

export interface GlossaryGroup {
  group: string;
  entries: GlossaryEntry[];
}

/** Group entries by `group`, preserving the order of first appearance. */
export function groupGlossary(entries: GlossaryEntry[]): GlossaryGroup[] {
  const groups: GlossaryGroup[] = [];
  const byName = new Map<string, GlossaryGroup>();
  for (const entry of entries) {
    let bucket = byName.get(entry.group);
    if (!bucket) {
      bucket = { group: entry.group, entries: [] };
      byName.set(entry.group, bucket);
      groups.push(bucket);
    }
    bucket.entries.push(entry);
  }
  return groups;
}

/** Case-insensitive lookup by exact term name. */
export function findGlossaryEntry(
  entries: GlossaryEntry[],
  term: string,
): GlossaryEntry | undefined {
  const needle = term.trim().toLocaleLowerCase();
  if (!needle) return undefined;
  return entries.find((e) => e.term.toLocaleLowerCase() === needle);
}
