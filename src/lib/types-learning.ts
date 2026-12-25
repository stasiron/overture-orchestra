// Educational mode. Mirrors of src-tauri/src/learning/ and config/learning.rs.

export type Pose = "idle" | "walk" | "talk" | "think" | "sleep";
export type Topic = "git" | "agents" | "terminal" | "technology" | "prompts";

export interface Concept {
  id: string;
  topic: Topic;
  title: string;
  short: string;
  full: string;
  why: string;
  /** "" = none. */
  example: string;
}

export interface Reaction {
  event: string;
  concept: string;
  text: string;
  /** A warning or "waiting for you". */
  important?: boolean;
}

export interface Question {
  id: string;
  ask: string;
  why: string;
  missing: string;
  askAbout: string;
  prefix: string;
  /** [] = text field only. */
  options: string[];
}

export interface Kind {
  id: string;
  label: string;
  match: string[];
  questions: Question[];
}

export interface AskFirst {
  label: string;
  why: string;
  text: string;
  on: boolean;
}

export interface Wizard {
  labels: Record<string, string>;
  kinds: Kind[];
  rules: (AskFirst & { id: string })[];
  askFirst: AskFirst;
}

export interface Place {
  /** A `data-learn` value. */
  id: string;
  label: string;
  about: string;
}

/** Data from the network: render as text, SVG only through `<img>`. */
export interface LearningPack {
  format: 1;
  version: string;
  language: "pl";
  buddy: { id: string; name: string; poses: Record<Pose, string> };
  labels: Record<string, string>;
  concepts: Concept[];
  reactions: Reaction[];
  wizard: Wizard | null;
  places: Place[];
}

export interface LearnEvent {
  name: string;
  projectId: string | null;
  anchor: string | null;
}

export interface LearningConfig {
  enabled: boolean;
  frequency: "often" | "normal" | "rare";
  motion: "move" | "still";
  mutedTopics: Topic[];
  /** The robot's local model; "" = the summary model. */
  model: string;
  style: "simple" | "normal";
  /** The robot may speak without a click. */
  selfTalk: boolean;
}

export interface Progress {
  version: 1;
  concepts: Record<
    string,
    { seen: number; lastSeenMs: number; known: boolean }
  >;
  log: {
    atMs: number;
    conceptId: string;
    event: string;
    projectId: string | null;
    text: string;
  }[];
}

export interface LearningStatus {
  pack: LearningPack | null;
  error: string | null;
  path: string;
  url: string;
  appVersion: string;
}
