// @ts-nocheck: plain Node script, the repository has no Node types.
// Joins learning-pack/ into one learning-pack.json (contract: .tasks/educational-mode.contract.md, 2-3).
import {
  mkdirSync,
  readFileSync,
  readdirSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import process from "node:process";
import { fileURLToPath, pathToFileURL } from "node:url";
import {
  EVENTS,
  LABELS,
  POSES,
  TOPICS,
  UNSAFE_SVG,
} from "./learning-pack-rules.mjs";

export { EVENTS };

/** `files`: path inside learning-pack/ → its text. */
export function buildPack(files, version) {
  const problems = [];
  const bad = (file, text) => problems.push(`${file}: ${text}`);
  const json = (file) => {
    if (files[file] === undefined) return bad(file, "file is missing");
    try {
      return JSON.parse(files[file]);
    } catch (e) {
      bad(file, `invalid JSON (${e.message})`);
    }
  };
  const text = (file, where, value, max = Infinity, min = 1) => {
    if (typeof value !== "string" || value.trim().length < min)
      bad(file, `${where} must be a non-empty text`);
    else if (value.length > max)
      bad(file, `${where} is longer than ${max} characters`);
  };
  const items = (folder) =>
    Object.keys(files)
      .filter((f) => f.startsWith(`${folder}/`) && f.endsWith(".json"))
      .sort()
      .flatMap((file) => {
        const list = json(file);
        if (list === undefined) return [];
        if (!Array.isArray(list)) return (bad(file, "must be an array"), []);
        return list.map((item) => ({ file, item: item ?? {} }));
      });

  const meta = json("pack.json") ?? {};
  if (meta.format !== 1) bad("pack.json", "format must be 1");
  if (meta.language !== "pl") bad("pack.json", 'language must be "pl"');
  for (const key of LABELS)
    text("pack.json", `labels.${key}`, meta.labels?.[key]);

  const buddy = json("buddy/buddy.json") ?? {};
  text("buddy/buddy.json", "id", buddy.id);
  text("buddy/buddy.json", "name", buddy.name);
  const poses = {};
  for (const pose of POSES) {
    const file = `buddy/${pose}.svg`;
    const svg = (files[file] ?? "").trim();
    if (!svg.startsWith("<svg")) bad(file, "must exist and start with <svg");
    // Namespace declarations are the only addresses an SVG needs.
    const body = svg.replace(/\sxmlns(:\w+)?\s*=\s*("[^"]*"|'[^']*')/g, "");
    for (const [rule, why] of UNSAFE_SVG) if (rule.test(body)) bad(file, why);
    poses[pose] = svg;
  }

  const ids = new Set();
  const concepts = items("concepts").map(({ file, item }) => {
    const at = `concept "${item.id}"`;
    if (!/^[a-z0-9]+(-[a-z0-9]+)*$/.test(item.id ?? ""))
      bad(file, `${at}: id must be kebab-case`);
    if (ids.has(item.id)) bad(file, `${at}: id is used twice`);
    ids.add(item.id);
    if (!TOPICS.includes(item.topic))
      bad(file, `${at}: unknown topic "${item.topic}"`);
    text(file, `${at}: title`, item.title);
    text(file, `${at}: short`, item.short, 160);
    text(file, `${at}: full`, item.full, 500);
    text(file, `${at}: why`, item.why, 240);
    text(file, `${at}: example`, item.example, 240, 0);
    return item;
  });

  const reactions = items("reactions").map(({ file, item }) => {
    const at = `reaction "${item.event}"`;
    if (!EVENTS.includes(item.event)) bad(file, `${at}: unknown event`);
    if (!ids.has(item.concept))
      bad(file, `${at}: unknown concept "${item.concept}"`);
    text(file, `${at}: text`, item.text, 200);
    if (!["boolean", "undefined"].includes(typeof item.important))
      bad(file, `${at}: important must be true or false`);
    return item;
  });

  const wizard = "wizard.json" in files ? (json("wizard.json") ?? null) : null;
  const pack = {
    format: 1,
    version,
    language: meta.language,
    buddy: { id: buddy.id, name: buddy.name, poses },
    labels: meta.labels,
    concepts,
    reactions,
    wizard,
  };
  return { pack, problems };
}

function main(out) {
  const root = join(dirname(fileURLToPath(import.meta.url)), "..");
  const source = join(root, "learning-pack");
  const files = {};
  for (const name of readdirSync(source, { recursive: true })) {
    const path = join(source, name);
    if (statSync(path).isFile())
      files[name.replaceAll("\\", "/")] = readFileSync(path, "utf8");
  }
  const { version } = JSON.parse(
    readFileSync(join(root, "package.json"), "utf8"),
  );
  const { pack, problems } = buildPack(files, version);
  const result = JSON.stringify(pack);
  // The app refuses a bigger file.
  if (Buffer.byteLength(result) > 5 * 1024 * 1024)
    problems.push("learning-pack.json: bigger than 5 MB");
  if (problems.length) {
    console.error(problems.join("\n"));
    process.exit(1);
  }
  const target = out
    ? resolve(out)
    : join(root, "src-tauri/target/learning-pack.json");
  mkdirSync(dirname(target), { recursive: true });
  writeFileSync(target, result);
  console.log(`Learning pack ${version} written to ${target}`);
}

if (
  process.argv[1] &&
  import.meta.url === pathToFileURL(process.argv[1]).href
) {
  main(process.argv[2]);
}
