// The chat with the robot. Mirrors of src-tauri/src/summary/buddy.rs and learning/chat.rs.

import type { LocalAnswer } from "$lib/types";

export interface BuddyPlace {
  /** A `data-learn` value. */
  id: string;
  about: string;
}

export interface BuddyRequest {
  /** New for every question; the answer has the same id. */
  id: string;
  /** "" = asked outside a project. */
  projectId: string;
  question: string;
  places: BuddyPlace[];
  /** The text of a terminal, only when it may be read; never saved. */
  terminal: string | null;
}

export type BuddyAnswer = LocalAnswer & { place?: string };

export interface BuddyChatEntry {
  atMs: number;
  role: "user" | "bot";
  text: string;
  place: string | null;
}

export interface BuddyChat {
  version: 1;
  /** Oldest first, at most 200. */
  messages: BuddyChatEntry[];
}
