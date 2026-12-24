import { invoke } from "@tauri-apps/api/core";
import type { LearningStatus, Progress } from "$lib/types-learning";

export const learningStatus = () => invoke<LearningStatus>("learning_status");

export const learningProgress = () => invoke<Progress>("learning_progress");

export const learningRecord = (
  conceptId: string,
  event: string,
  projectId: string | null,
  text: string,
) => invoke<Progress>("learning_record", { conceptId, event, projectId, text });

export const learningSetKnown = (conceptId: string, known: boolean) =>
  invoke<Progress>("learning_set_known", { conceptId, known });

export const learningReset = () => invoke<Progress>("learning_reset");
