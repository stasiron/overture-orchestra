import { invoke } from "@tauri-apps/api/core";
import type { CheckMark } from "$lib/types-checks";

export const checksMarks = () =>
  invoke<Record<string, CheckMark>>("checks_marks");

export const checksMark = (
  key: string,
  text: string,
  done: boolean,
  note: string,
) => invoke<void>("checks_mark", { key, text, done, note });
