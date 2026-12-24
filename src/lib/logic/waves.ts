import type { BranchInfo, Plan } from "$lib/types";
import type { ReviewLevel } from "$lib/types-skills";
import type { TaskState } from "./board";
import { oneLine } from "./deploy";
import { layers } from "./tree";

export const REVIEW_LEVELS: { id: ReviewLevel; label: string }[] = [
  { id: "auto", label: "Auto" },
  { id: "off", label: "Off" },
  { id: "low", label: "Low" },
  { id: "medium", label: "Medium" },
  { id: "high", label: "High" },
];

export interface WaveStatus {
  index: number;
  stepIds: number[];
  /** Every step is done or ready to merge, and none is being worked on. */
  finished: boolean;
  /** Every step is done and its branch is merged. */
  closed: boolean;
}

const merged = (b: BranchInfo | undefined) =>
  !b || b.mergedIntoBase || b.aheadBase === 0;

/** Waves = columns of the board (`layers`). A draft plan has no finished or closed wave. */
export function waveStatus(
  plan: Plan,
  states: Record<number, TaskState>,
  branches: Record<number, BranchInfo> = {},
): WaveStatus[] {
  const draft = plan.status === "draft";
  return layers(plan).map((steps, index) => {
    const ids = steps.map((s) => s.id);
    const st = (id: number) => states[id];
    const closed =
      !draft && ids.every((id) => st(id) === "done" && merged(branches[id]));
    const finished =
      !draft &&
      ids.every((id) => st(id) === "done" || st(id) === "merge-pending");
    return { index, stepIds: ids, finished: finished || closed, closed };
  });
}

/** Request for a new orchestrator (for the model, so in Polish) to close a finished wave; the human sends it. */
export function closeWavePrompt(
  plan: Plan,
  wave: WaveStatus,
  branches: Record<number, BranchInfo> = {},
  review: ReviewLevel = "auto",
): string {
  const n = wave.index + 1;
  const list = wave.stepIds
    .map(
      (id) =>
        `#${id} (\`${branches[id]?.name ?? `2o/${plan.slug}/step-${id}`}\`)`,
    )
    .join(", ");
  const target = plan.targetBranch
    ? `\`${plan.targetBranch}\``
    : "`targetBranch`";
  const check =
    review === "off"
      ? "Nie rób osobnego przeglądu kodu"
      : `Zrób przegląd scalonej fali według instrukcji (poziom: ${review})`;
  return oneLine(
    `Zamknij falę ${n} planu \`${plan.file}\`: scal gałęzie kroków ${list} do ${target}, rozwiąż konflikty,
     uruchom \`verify\` tych kroków i testy projektu, porównaj wynik z celem planu i treścią kroków.
     ${check}. Popraw znalezione błędy.
     Potem przy scalonych krokach ustaw "done": true w głównym pliku planu i zrób commit;
     krok z nierozwiązanym poważnym błędem nie dostaje done.
     Na początku \`notes\` w planie dopisz jedno zdanie „Fala ${n}: …” i które kroki są teraz gotowe.
     Nie uruchamiaj agentów, nie usuwaj gałęzi ani worktree.`,
  );
}
