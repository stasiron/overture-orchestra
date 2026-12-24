// @ts-nocheck: plain Node script, the repository has no Node types.
// The check of wizard.json (contract point 8).
export const WIZARD_LABELS =
  "title kindStep questionStep resultStep next back cancel unknown answerPlaceholder before after whyFix missing added rules use tooLong needsHelp fix sendAnyway dontAskAgain askAbout askAboutWhy".split(
    " ",
  );

/** \`bad\` and \`text\` report problems the way buildPack does. */
export function checkWizard(wizard, bad, text) {
  const file = "wizard.json";
  const list = (where, value) => {
    if (Array.isArray(value) && value.length) return value;
    bad(file, `${where} must be a non-empty list`);
    return [];
  };
  const seen = new Set();
  const unique = (where, id) => {
    text(file, `${where}: id`, id);
    if (seen.has(id)) bad(file, `${where}: id is used twice`);
    seen.add(id);
  };
  const fields = (where, item, names) =>
    names.forEach((n) => text(file, `${where}: ${n}`, item?.[n]));
  const option = (where, item) => {
    fields(where, item, ["label", "why", "text"]);
    if (typeof item?.on !== "boolean")
      bad(file, `${where}: on must be true or false`);
  };

  fields("labels", wizard?.labels, WIZARD_LABELS);
  for (const kind of list("kinds", wizard?.kinds)) {
    const at = `kind "${kind?.id}"`;
    unique(at, kind?.id);
    fields(at, kind, ["label"]);
    for (const m of list(`${at}: match`, kind?.match))
      text(file, `${at}: match`, m);
    const questions = list(`${at}: questions`, kind?.questions);
    if (questions.length < 3 || questions.length > 5)
      bad(file, `${at}: needs 3 to 5 questions`);
    for (const q of questions) {
      const where = `question "${q?.id}"`;
      unique(where, q?.id);
      fields(where, q, ["ask", "why", "missing", "askAbout", "prefix"]);
      if (!Array.isArray(q?.options))
        bad(file, `${where}: options must be a list`);
      else q.options.forEach((o) => text(file, `${where}: option`, o));
    }
  }
  for (const rule of list("rules", wizard?.rules)) {
    unique(`rule "${rule?.id}"`, rule?.id);
    option(`rule "${rule?.id}"`, rule);
  }
  option("askFirst", wizard?.askFirst);
}
