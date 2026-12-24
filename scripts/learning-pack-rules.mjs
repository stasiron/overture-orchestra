// Fixed lists of the learning pack (contract points 2 and 3).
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
