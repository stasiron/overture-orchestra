// @ts-nocheck: plain Node script, the repository has no Node types.
// Fixed lists of the learning pack and the drawing check (contract points 2 and 3).
export const POSES = ["idle", "walk", "talk", "think", "sleep"];
export const TOPICS = ["git", "agents", "terminal", "technology", "prompts"];
export const LABELS =
  "knock more known close why example openLearn quietHour hello".split(" ");
// The test compares the git and tab names with GIT_ACTIONS and TabId.
export const EVENTS = [
  ..."fetch pull pullMerge push stage stageAll unstage commit stash stashPop newBranch switch checkoutRemote mergeBase abortMerge undoCommit revert discard clone conflict secret-file"
    .split(" ")
    .map((a) => `git.${a}`),
  ..."started waiting finished failed".split(" ").map((s) => `agent.${s}`),
  ..."board terminals git map checks deploy history"
    .split(" ")
    .map((t) => `tab.${t}`),
  ..."now skills settings".split(" ").map((s) => `screen.${s}`),
  "prompt.improved",
];

export const UNSAFE_SVG = [
  [/<script/i, "contains <script"],
  [/[\s/"']on[a-z]+\s*=/i, "contains an on…= attribute"],
  [
    /[a-z]+:\/\/|["'(=]\s*\/\/|@import|href\s*=\s*["'](?!#)|url\(\s*["']?(?!#)/i,
    "points to an external address",
  ],
];

export const PLACE_ID = /^[a-z0-9]+([.-][a-z0-9]+)*$/;

export function checkPlaces(files, json, bad, text) {
  if (!("places.json" in files)) return [];
  const list = json("places.json");
  if (!Array.isArray(list)) {
    if (list !== undefined) bad("places.json", "must be an array");
    return [];
  }
  const seen = new Set();
  return list.map((item) => {
    const place = item ?? {};
    const at = `place "${place.id}"`;
    if (!PLACE_ID.test(place.id ?? "")) bad("places.json", `${at}: invalid id`);
    if (seen.has(place.id)) bad("places.json", `${at}: id is used twice`);
    seen.add(place.id);
    text("places.json", `${at}: label`, place.label, 60);
    text("places.json", `${at}: about`, place.about, 150);
    return place;
  });
}

export function buildBuddy(files, json, bad, text) {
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
  return { id: buddy.id, name: buddy.name, poses };
}
