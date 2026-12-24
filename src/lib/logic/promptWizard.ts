// The prompt wizard (contract point 8): a fixed template, never a model.
import type { Kind, Wizard } from "$lib/types-learning";

export const MAX_PROMPT_CHARS = 2000;

/** question id → answer; null = "Nie wiem"; no entry or "" = skipped. */
export type Answers = Record<string, string | null>;

export interface Addition {
  text: string;
  why: string;
}

/** Same cleaning as src-tauri/src/command/sanitize.rs, but nothing is cut. */
export function cleanPrompt(text: string): { text: string; tooLong: boolean } {
  const clean = text
    .replace(/[\r\n\t]/g, " ")
    .replace(/["^&|<>%!`]/g, "")
    .split(/\s+/)
    .filter(Boolean)
    .join(" ");
  return { text: clean, tooLong: [...clean].length > MAX_PROMPT_CHARS };
}

/** A hint from the earliest matching word; the person can change it. A fault wins
 * anywhere: "strona nie działa" names the site first, but is a repair. */
export function detectKind(text: string, wizard: Wizard): Kind | null {
  const low = text.toLowerCase();
  let best: Kind | null = null;
  let at = Infinity;
  for (const kind of wizard.kinds)
    for (const word of kind.match) {
      // The words are stems, so only the start has to be a word boundary.
      const stem = word.toLowerCase().replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
      const index = low.search(new RegExp(`(?<!\\p{L})${stem}`, "u"));
      if (index >= 0 && kind.id === "fix") return kind;
      if (index >= 0 && index < at) [best, at] = [kind, index];
    }
  return best;
}

export function needsHelp(text: string): boolean {
  const trimmed = text.trim();
  if (!trimmed || trimmed.startsWith("/")) return false;
  return trimmed.split(/\s+/).length < 8;
}

/** What the prompt does not say yet. */
export function reasons(kind: Kind, answers: Answers = {}): string[] {
  return kind.questions
    .filter((q) => !cleanPrompt(answers[q.id] ?? "").text)
    .map((q) => q.missing);
}

/** Cleaned first, so the full stop survives the removed characters. */
export function sentence(text: string): string {
  const clean = cleanPrompt(text).text.replace(/[\s.,;:]+$/, "");
  return !clean || /[?…]$/.test(clean) ? clean : `${clean}.`;
}

export function buildPrompt(
  wizard: Wizard,
  kind: Kind,
  original: string,
  answers: Answers,
  ruleIds: string[] = wizard.rules.filter((r) => r.on).map((r) => r.id),
  askFirst: boolean = wizard.askFirst.on,
): { text: string; tooLong: boolean; added: Addition[] } {
  const added: Addition[] = [];
  const start = sentence(original);
  const add = (text: string, why: string) => {
    const clean = sentence(text);
    // Improving an improved prompt must not repeat the rules.
    if (clean && !start.includes(clean)) added.push({ text: clean, why });
  };
  for (const q of kind.questions) {
    const answer = sentence(answers[q.id] ?? "");
    if (answer) add(`${q.prefix}: ${answer}`, q.why);
  }
  for (const rule of wizard.rules)
    if (ruleIds.includes(rule.id)) add(rule.text, rule.why);
  const unknown = kind.questions
    .filter((q) => answers[q.id] === null)
    .map((q) => q.askAbout);
  if (unknown.length)
    add(
      `${wizard.labels.askAbout}: ${unknown.join(", ")}`,
      wizard.labels.askAboutWhy,
    );
  if (askFirst) add(wizard.askFirst.text, wizard.askFirst.why);
  const parts = [start, ...added.map((a) => a.text)];
  return { ...cleanPrompt(parts.join(" ")), added };
}
